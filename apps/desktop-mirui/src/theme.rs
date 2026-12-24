//! 共享皮肤令牌到 mirui Theme 的桥接：3 套皮肤 × 2 种明暗共 6 个主题。

use gfs_skin::{ColorScheme, Rgba, ResolvedSkin};
use mirui::prelude::*;

macro_rules! tokens {
    ($($name:ident => $key:literal,)*) => {
        $(pub const $name: ColorToken = ColorToken::custom($key);)*
        pub const ALL: &[(&str, ColorToken)] = &[$(($key, $name)),*];
    };
}

tokens! {
    CANVAS => "gfs.canvas",
    SURFACE1 => "gfs.surface1",
    SURFACE2 => "gfs.surface2",
    HAIRLINE => "gfs.hairline",
    HAIRLINE_STRONG => "gfs.hairline_strong",
    INK => "gfs.ink",
    INK2 => "gfs.ink2",
    INK3 => "gfs.ink3",
    HOVER => "gfs.hover",
    PRESS => "gfs.press",
    CONTROL => "gfs.control",
    CONTROL_HOVER => "gfs.control_hover",
    ACCENT => "gfs.accent",
    ACCENT_INK => "gfs.accent_ink",
    ON_ACCENT => "gfs.on_accent",
    ACTION => "gfs.action",
    ON_ACTION => "gfs.on_action",
    ACTION_HOVER => "gfs.action_hover",
    ACTION_ACTIVE => "gfs.action_active",
    DOT_OFF => "gfs.dot_off",
    PAPER => "gfs.paper",
    ON_PAPER => "gfs.on_paper",
    PAPER_DOT_OFF => "gfs.paper_dot_off",
    RED => "gfs.red",
    OK => "gfs.ok",
    WARN => "gfs.warn",
    URGENT => "gfs.urgent",
    ON_URGENT => "gfs.on_urgent",
    FLYOUT => "gfs.flyout",
    TIP => "gfs.tip",
    SCRIM => "gfs.scrim",
    SCROLL_THUMB => "gfs.scroll_thumb",
    SCROLL_THUMB_HOVER => "gfs.scroll_thumb_hover",
    CHOICE_TRACK => "gfs.choice_track",
    CHOICE_PILL => "gfs.choice_pill",
    CHOICE_PILL_TEXT => "gfs.choice_pill_text",
    CHOICE_TEXT => "gfs.choice_text",
    CHOICE_PILL_BORDER => "gfs.choice_pill_border",
    INPUT_BG => "gfs.input_bg",
    INPUT_BORDER => "gfs.input_border",
    INPUT_FOCUS_BORDER => "gfs.input_focus_border",
    NAV_SELECTED_BG => "gfs.nav_selected_bg",
    NAV_SELECTED_FG => "gfs.nav_selected_fg",
    NAV_SELECTED_BORDER => "gfs.nav_selected_border",
    TOAST_BG => "gfs.toast_bg",
    TOAST_FG => "gfs.toast_fg",
    TOAST_BORDER => "gfs.toast_border",
    MENU_BG => "gfs.menu_bg",
    MENU_HOVER => "gfs.menu_hover",
    AIR_ICE => "gfs.air_ice",
    AIR_SILVER => "gfs.air_silver",
    AIR_MINT => "gfs.air_mint",
    LAYER => "gfs.layer",
    LAYER_STRONG => "gfs.layer_strong",
    RIM_TOP => "gfs.rim_top",
    RIM_BOTTOM => "gfs.rim_bottom",
    GLASS => "gfs.glass",
    GLASS_STRONG => "gfs.glass_strong",
    GLASS_HOVER => "gfs.glass_hover",
    GLASS_PRESS => "gfs.glass_press",
    GLASS_RIM_TOP => "gfs.glass_rim_top",
    GLASS_RIM_BOTTOM => "gfs.glass_rim_bottom",
    INK_RIM_TOP => "gfs.ink_rim_top",
    INK_RIM_BOTTOM => "gfs.ink_rim_bottom",
    JADE => "gfs.jade",
    JADE_WASH => "gfs.jade_wash",
    EMBER => "gfs.ember",
    EMBER_WASH => "gfs.ember_wash",
    SHADOW => "gfs.shadow",
    SHADOW_STRONG => "gfs.shadow_strong",
}

fn color(rgba: Rgba) -> Color {
    Color::rgba(rgba.r, rgba.g, rgba.b, rgba.a)
}

pub fn theme_id(skin_id: &str, scheme: ColorScheme) -> String {
    let skin = gfs_skin::resolve(skin_id, scheme);
    format!(
        "gfs-{}-{}",
        skin.id,
        if scheme == ColorScheme::Dark {
            "dark"
        } else {
            "light"
        }
    )
}

pub fn resolved(skin_id: &str, dark: bool) -> ResolvedSkin {
    gfs_skin::resolve(skin_id, ColorScheme::from_dark(dark))
}

fn build_theme(skin_id: &str, scheme: ColorScheme) -> Theme {
    let skin = gfs_skin::resolve(skin_id, scheme);
    let p = skin.palette;
    let c = skin.components;
    let m = skin.materials;
    let scheme_id = if scheme == ColorScheme::Dark { "dark" } else { "light" };
    let dark = scheme == ColorScheme::Dark;
    let mut theme = if dark { Theme::dark() } else { Theme::light() };
    theme = theme
        .with_info(ThemeInfo::new(
            format!("gfs-{}-{scheme_id}", skin.id),
            format!("{} {}", skin.name, if dark { "Dark" } else { "Light" }),
            "GitHub Fork Sync 共享皮肤",
        ))
        .with_many([
            (ColorToken::Surface, color(p.canvas)),
            (ColorToken::OnSurface, color(p.ink)),
            (ColorToken::SurfaceVariant, color(p.surface2)),
            (ColorToken::OnSurfaceVariant, color(p.ink2)),
            (ColorToken::Outline, color(p.hairline_strong)),
            (ColorToken::Primary, color(p.action)),
            (ColorToken::OnPrimary, color(p.on_action)),
            (ColorToken::Secondary, color(p.action_hover)),
            (ColorToken::OnSecondary, color(p.on_action)),
            (ColorToken::Tertiary, color(p.accent)),
            (ColorToken::OnTertiary, color(p.on_accent)),
            (ColorToken::Success, color(p.ok)),
            (ColorToken::Error, color(p.urgent)),
            (ColorToken::Shadow, color(m.shadow)),
        ]);
    let palette = [
        (CANVAS, p.canvas),
        (SURFACE1, p.surface1),
        (SURFACE2, p.surface2),
        (HAIRLINE, p.hairline),
        (HAIRLINE_STRONG, p.hairline_strong),
        (INK, p.ink),
        (INK2, p.ink2),
        (INK3, p.ink3),
        (HOVER, p.hover),
        (PRESS, p.press),
        (CONTROL, p.control),
        (CONTROL_HOVER, p.control_hover),
        (ACCENT, p.accent),
        (ACCENT_INK, p.accent_ink),
        (ON_ACCENT, p.on_accent),
        (ACTION, p.action),
        (ON_ACTION, p.on_action),
        (ACTION_HOVER, p.action_hover),
        (ACTION_ACTIVE, p.action_active),
        (DOT_OFF, p.dot_off),
        (PAPER, p.paper),
        (ON_PAPER, p.on_paper),
        (PAPER_DOT_OFF, p.paper_dot_off),
        (RED, p.red),
        (OK, p.ok),
        (WARN, p.warn),
        (URGENT, p.urgent),
        (ON_URGENT, p.on_urgent),
        (FLYOUT, p.flyout),
        (TIP, p.tip),
        (SCRIM, p.scrim),
        (SCROLL_THUMB, p.scroll_thumb),
        (SCROLL_THUMB_HOVER, p.scroll_thumb_hover),
        (CHOICE_TRACK, c.choice_track),
        (CHOICE_PILL, c.choice_pill),
        (CHOICE_PILL_TEXT, c.choice_pill_text),
        (CHOICE_TEXT, c.choice_text),
        (CHOICE_PILL_BORDER, c.choice_pill_border),
        (INPUT_BG, c.input_bg),
        (INPUT_BORDER, c.input_border),
        (INPUT_FOCUS_BORDER, c.input_focus_border),
        (NAV_SELECTED_BG, c.nav_selected_bg),
        (NAV_SELECTED_FG, c.nav_selected_fg),
        (NAV_SELECTED_BORDER, c.nav_selected_border),
        (TOAST_BG, c.toast_bg),
        (TOAST_FG, c.toast_fg),
        (TOAST_BORDER, c.toast_border),
        (MENU_BG, c.menu_bg),
        (MENU_HOVER, c.menu_hover),
        (AIR_ICE, m.air_ice),
        (AIR_SILVER, m.air_silver),
        (AIR_MINT, m.air_mint),
        (LAYER, m.layer),
        (LAYER_STRONG, m.layer_strong),
        (RIM_TOP, m.rim_top),
        (RIM_BOTTOM, m.rim_bottom),
        (GLASS, m.glass),
        (GLASS_STRONG, m.glass_strong),
        (GLASS_HOVER, m.glass_hover),
        (GLASS_PRESS, m.glass_press),
        (GLASS_RIM_TOP, m.glass_rim_top),
        (GLASS_RIM_BOTTOM, m.glass_rim_bottom),
        (INK_RIM_TOP, m.ink_rim_top),
        (INK_RIM_BOTTOM, m.ink_rim_bottom),
        (JADE, m.jade),
        (JADE_WASH, m.jade_wash),
        (EMBER, m.ember),
        (EMBER_WASH, m.ember_wash),
        (SHADOW, m.shadow),
        (SHADOW_STRONG, m.shadow_strong),
    ];
    for (token, rgba) in palette {
        theme.set_custom(token_key(token), color(rgba));
    }
    theme
}

fn token_key(token: ColorToken) -> &'static str {
    match token {
        ColorToken::Custom(_) => {
            for &(key, value) in ALL {
                if matches!((value, token), (ColorToken::Custom(a), ColorToken::Custom(b)) if a == b) {
                    return key;
                }
            }
            ""
        }
        _ => "",
    }
}

pub fn install<B: Surface, F: RendererFactory<B>>(app: &mut App<B, F>) {
    for spec in gfs_skin::skins() {
        for scheme in [ColorScheme::Light, ColorScheme::Dark] {
            let theme = build_theme(spec.id, scheme);
            app.register_theme(theme);
        }
    }
}

pub fn apply<B: Surface, F: RendererFactory<B>>(app: &mut App<B, F>, skin_id: &str, dark: bool) {
    let id = theme_id(skin_id, ColorScheme::from_dark(dark));
    if let Err(error) = app.set_theme(id.as_str()) {
        log::warn!("切换主题 {id} 失败: {error:?}");
    }
}
