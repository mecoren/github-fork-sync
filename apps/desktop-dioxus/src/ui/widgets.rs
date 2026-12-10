use dioxus_native::prelude::*;
use gfs_state::icon_name::Icon;

use crate::{
    app::AppModel,
    icons::IconView,
    theme::{self, Palette, ThemeState},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    #[default]
    Plain,
    Accent,
    Danger,
    Ghost,
}

#[component]
pub fn Button(
    label: String,
    #[props(default)] icon: Option<Icon>,
    #[props(default)] tone: Tone,
    #[props(default)] disabled: bool,
    #[props(default)] icon_only: bool,
    #[props(default)] busy: bool,
    #[props(default)] stretch: bool,
    #[props(default)] tooltip: Option<String>,
    onclick: EventHandler<MouseEvent>,
) -> Element {
    let model = use_context::<AppModel>();
    let _ = (model.revision)();
    let theme = model.theme();
    let palette = theme.palette;
    let font = theme.font(13.0);
    let (background, foreground, border, hover_class) = match tone {
        Tone::Plain => (
            palette.control.css(),
            palette.ink.css(),
            palette.stroke.css(),
            "g-btn-plain",
        ),
        Tone::Accent => (
            palette.accent.css(),
            palette.on_accent.css(),
            "transparent".to_owned(),
            "g-btn-accent",
        ),
        Tone::Danger => (
            palette.danger.css(),
            palette.on_danger.css(),
            "transparent".to_owned(),
            "g-btn-danger",
        ),
        Tone::Ghost => (
            "transparent".to_owned(),
            palette.ink.css(),
            "transparent".to_owned(),
            "g-hover",
        ),
    };
    let border_bottom = if tone == Tone::Plain {
        format!("border-bottom:1px solid {};", palette.control_edge.css())
    } else {
        String::new()
    };
    let width = if icon_only {
        "width:32px;".to_owned()
    } else if stretch {
        "width:100%;".to_owned()
    } else {
        String::new()
    };
    let opacity = if disabled { "opacity:0.48;" } else { "" };
    let icon_color = if tone == Tone::Accent || tone == Tone::Danger {
        foreground.clone()
    } else {
        palette.ink.css()
    };
    let mut hover_play = use_signal(|| 0u64);
    let icon_el = if busy {
        rsx! { Spinner { size: 16.0, color: icon_color.clone() } }
    } else if let Some(icon) = icon {
        rsx! { IconView { icon, size: 16.0, color: icon_color.clone(), motion: true, trigger: Some(hover_play()) } }
    } else {
        rsx! {}
    };
    let label_el = if icon_only {
        rsx! {}
    } else {
        rsx! { span { style: "white-space:nowrap;", "{label}" } }
    };
    let hover_model = model.clone();
    let leave_model = model.clone();
    let hover_text = tooltip.clone();
    rsx! {
        button {
            r#type: "button",
            class: "{hover_class}",
            style: "height:32px;{width}padding:0 12px;display:flex;align-items:center;justify-content:center;gap:6px;border:1px solid {border};border-radius:4px;background:{background};color:{foreground};font-size:{font}px;font-weight:400;white-space:nowrap;flex:0 0 auto;{border_bottom}{opacity}",
            onmouseenter: move |_| {
                hover_play.set(hover_play() + 1);
                if let Some(text) = &hover_text {
                    hover_model.set_tooltip(text.clone());
                }
            },
            onmouseleave: move |_| leave_model.clear_tooltip(),
            onclick: move |event| {
                if !disabled {
                    onclick.call(event);
                }
            },
            {icon_el}
            {label_el}
        }
    }
}

#[component]
pub fn Spinner(size: f32, color: String) -> Element {
    let model = use_context::<AppModel>();
    let _ = (model.frame)();
    let angle = if model.reduce_motion {
        0.0
    } else {
        ((model.frame)() as f32 * 4.8) % 360.0
    };
    let stroke = (size * 0.08).max(1.0);
    rsx! {
        div {
            style: "width:{size}px;height:{size}px;border:{stroke}px solid {color};border-right-color:transparent;border-radius:50%;opacity:0.85;flex:0 0 auto;transform:rotate({angle:.1}deg);",
        }
    }
}

#[component]
pub fn Checkbox(
    checked: bool,
    #[props(default)] indeterminate: bool,
    onchange: EventHandler<bool>,
) -> Element {
    let model = use_context::<AppModel>();
    let _ = (model.revision)();
    let theme = model.theme();
    let palette = theme.palette;
    let background = if checked {
        palette.accent.css()
    } else {
        palette.background.css()
    };
    let border = if checked || indeterminate {
        palette.accent.css()
    } else {
        palette.stroke_strong.css()
    };
    let on_accent = palette.on_accent.css();
    rsx! {
        div {
            style: "width:16px;height:16px;border-radius:4px;border:1px solid {border};background:{background};display:flex;align-items:center;justify-content:center;flex:0 0 auto;",
            onclick: move |event| {
                event.stop_propagation();
                onchange.call(!checked);
            },
            if checked {
                IconView { icon: Icon::Check, size: 11.0, color: palette.on_accent.css() }
            } else if indeterminate {
                div { style: "width:8px;height:1.5px;border-radius:1px;background:{on_accent};" }
            }
        }
    }
}

#[component]
pub fn PageHeader(title: String, subtitle: String, children: Element) -> Element {
    let model = use_context::<AppModel>();
    let _ = (model.revision)();
    let theme = model.theme();
    let palette = theme.palette;
    let title_font = theme.font(20.0);
    let sub_font = theme.font(12.0);
    let ink = palette.ink.css();
    let muted = palette.muted.css();
    let display = theme::DISPLAY;
    rsx! {
        div {
            style: "height:32px;display:flex;align-items:center;gap:16px;flex:0 0 32px;",
            div {
                style: "display:flex;align-items:baseline;gap:8px;min-width:0;",
                div { style: "font-family:{display};font-size:{title_font}px;color:{ink};white-space:nowrap;", "{title}" }
                div { style: "font-size:{sub_font}px;color:{muted};white-space:nowrap;overflow:hidden;text-overflow:ellipsis;", "{subtitle}" }
            }
            div { style: "flex:1;" }
            {children}
        }
    }
}

#[component]
pub fn EmptyState(icon: Icon, title: String, hint: String, children: Element) -> Element {
    let model = use_context::<AppModel>();
    let _ = (model.revision)();
    let theme = model.theme();
    let palette = theme.palette;
    let title_font = theme.font(13.5);
    let hint_font = theme.font(12.5);
    let ink = palette.ink.css();
    let muted = palette.muted.css();
    rsx! {
        div {
            style: "display:flex;flex:1;flex-direction:column;align-items:center;justify-content:center;gap:10px;padding:24px;text-align:center;",
            IconView { icon, size: 40.0, color: palette.faint.css() }
            div { style: "font-size:{title_font}px;color:{ink};font-weight:400;", "{title}" }
            div { style: "font-size:{hint_font}px;color:{muted};max-width:420px;line-height:1.5;", "{hint}" }
            {children}
        }
    }
}

/// Argus 输入框面：空闲 `stroke` 描边 + 悬停淡 accent 提亮；聚焦
/// `layer_strong` 面 + 2px accent 底边；有内容 accent 55% 描边 + 淡 accent 面
/// + 1px accent 底边。返回（输入框边框/底色片段, 附加 class）。
pub fn input_face(palette: &Palette, focused: bool, filled: bool) -> (String, &'static str) {
    if filled {
        (
            format!(
                "border:1px solid {};background:{};",
                palette.accent.with_alpha(0.55).css(),
                theme::mix(palette.control, palette.accent, 0.09).css()
            ),
            "",
        )
    } else if focused {
        (
            format!(
                "border:1px solid {};background:{};",
                palette.stroke.css(),
                palette.layer_strong.css()
            ),
            "",
        )
    } else {
        (
            format!("border:1px solid {};", palette.stroke.css()),
            "g-input-idle",
        )
    }
}

/// 输入框底边覆盖层：聚焦 2px accent、有内容 1px accent、空闲 `control_edge`
/// 叠在 1px 描边下方形成更强底边；与 [`input_face`] 成对使用。
pub fn input_edge_style(palette: &Palette, focused: bool, filled: bool) -> String {
    if focused || filled {
        let height = if focused { 2.0 } else { 1.0 };
        format!(
            "position:absolute;left:3px;right:3px;bottom:0;height:{height}px;background:{};pointer-events:none;",
            palette.accent.css()
        )
    } else {
        format!(
            "position:absolute;left:3px;right:3px;bottom:-1px;height:1px;background:{};pointer-events:none;",
            palette.control_edge.css()
        )
    }
}

pub fn font_style(theme: &ThemeState, size: f32) -> String {
    format!("font-size:{:.2}px;", theme.font(size))
}

pub fn dot(theme: &ThemeState, color: theme::Color, size: f32) -> String {
    format!(
        "width:{size}px;height:{size}px;border-radius:50%;background:{};flex:0 0 auto;",
        color.css()
    )
}
