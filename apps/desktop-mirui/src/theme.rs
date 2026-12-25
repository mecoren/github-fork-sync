//! 共享皮肤令牌到 mirui Theme 的桥接：与 gfs-skin 的全部皮肤 × 2 种明暗同步。

use gfs_skin::{ColorScheme, ResolvedSkin, Rgba};
use mirui::prelude::*;
use mirui::ui::theme::ColorTokenKey;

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
    CLEAR => "gfs.clear",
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
    let scheme_id = if scheme == ColorScheme::Dark {
        "dark"
    } else {
        "light"
    };
    let dark = scheme == ColorScheme::Dark;
    let mut theme = if dark { Theme::dark() } else { Theme::light() };
    theme = theme
        .with_info(ThemeInfo::from_owned(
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
    theme.set_custom("gfs.clear", Color::rgba(0, 0, 0, 0));
    theme
}

fn token_key(token: ColorToken) -> &'static str {
    match token {
        ColorToken::Custom(_) => {
            for &(key, value) in ALL {
                if matches!((value, token), (ColorToken::Custom(a), ColorToken::Custom(b)) if a == b)
                {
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
    if let Err(error) = app.set_theme(id.clone()) {
        log::warn!("切换主题 {id} 失败: {error:?}");
    }
}

const fn raw(name: &'static str) -> u64 {
    ColorTokenKey::from_str(name).raw()
}

const K_GFS_CANVAS: u64 = raw("gfs.canvas");
const K_GFS_SURFACE1: u64 = raw("gfs.surface1");
const K_GFS_SURFACE2: u64 = raw("gfs.surface2");
const K_GFS_HAIRLINE: u64 = raw("gfs.hairline");
const K_GFS_HAIRLINE_STRONG: u64 = raw("gfs.hairline_strong");
const K_GFS_INK: u64 = raw("gfs.ink");
const K_GFS_INK2: u64 = raw("gfs.ink2");
const K_GFS_INK3: u64 = raw("gfs.ink3");
const K_GFS_HOVER: u64 = raw("gfs.hover");
const K_GFS_PRESS: u64 = raw("gfs.press");
const K_GFS_CONTROL: u64 = raw("gfs.control");
const K_GFS_CONTROL_HOVER: u64 = raw("gfs.control_hover");
const K_GFS_ACCENT: u64 = raw("gfs.accent");
const K_GFS_ACCENT_INK: u64 = raw("gfs.accent_ink");
const K_GFS_ON_ACCENT: u64 = raw("gfs.on_accent");
const K_GFS_ACTION: u64 = raw("gfs.action");
const K_GFS_ON_ACTION: u64 = raw("gfs.on_action");
const K_GFS_ACTION_HOVER: u64 = raw("gfs.action_hover");
const K_GFS_ACTION_ACTIVE: u64 = raw("gfs.action_active");
const K_GFS_DOT_OFF: u64 = raw("gfs.dot_off");
const K_GFS_PAPER: u64 = raw("gfs.paper");
const K_GFS_ON_PAPER: u64 = raw("gfs.on_paper");
const K_GFS_PAPER_DOT_OFF: u64 = raw("gfs.paper_dot_off");
const K_GFS_RED: u64 = raw("gfs.red");
const K_GFS_OK: u64 = raw("gfs.ok");
const K_GFS_WARN: u64 = raw("gfs.warn");
const K_GFS_URGENT: u64 = raw("gfs.urgent");
const K_GFS_ON_URGENT: u64 = raw("gfs.on_urgent");
const K_GFS_FLYOUT: u64 = raw("gfs.flyout");
const K_GFS_TIP: u64 = raw("gfs.tip");
const K_GFS_SCRIM: u64 = raw("gfs.scrim");
const K_GFS_SCROLL_THUMB: u64 = raw("gfs.scroll_thumb");
const K_GFS_SCROLL_THUMB_HOVER: u64 = raw("gfs.scroll_thumb_hover");
const K_GFS_CHOICE_TRACK: u64 = raw("gfs.choice_track");
const K_GFS_CHOICE_PILL: u64 = raw("gfs.choice_pill");
const K_GFS_CHOICE_PILL_TEXT: u64 = raw("gfs.choice_pill_text");
const K_GFS_CHOICE_TEXT: u64 = raw("gfs.choice_text");
const K_GFS_CHOICE_PILL_BORDER: u64 = raw("gfs.choice_pill_border");
const K_GFS_INPUT_BG: u64 = raw("gfs.input_bg");
const K_GFS_INPUT_BORDER: u64 = raw("gfs.input_border");
const K_GFS_INPUT_FOCUS_BORDER: u64 = raw("gfs.input_focus_border");
const K_GFS_NAV_SELECTED_BG: u64 = raw("gfs.nav_selected_bg");
const K_GFS_NAV_SELECTED_FG: u64 = raw("gfs.nav_selected_fg");
const K_GFS_NAV_SELECTED_BORDER: u64 = raw("gfs.nav_selected_border");
const K_GFS_TOAST_BG: u64 = raw("gfs.toast_bg");
const K_GFS_TOAST_FG: u64 = raw("gfs.toast_fg");
const K_GFS_TOAST_BORDER: u64 = raw("gfs.toast_border");
const K_GFS_MENU_BG: u64 = raw("gfs.menu_bg");
const K_GFS_MENU_HOVER: u64 = raw("gfs.menu_hover");
const K_GFS_AIR_ICE: u64 = raw("gfs.air_ice");
const K_GFS_AIR_SILVER: u64 = raw("gfs.air_silver");
const K_GFS_AIR_MINT: u64 = raw("gfs.air_mint");
const K_GFS_LAYER: u64 = raw("gfs.layer");
const K_GFS_LAYER_STRONG: u64 = raw("gfs.layer_strong");
const K_GFS_RIM_TOP: u64 = raw("gfs.rim_top");
const K_GFS_RIM_BOTTOM: u64 = raw("gfs.rim_bottom");
const K_GFS_GLASS: u64 = raw("gfs.glass");
const K_GFS_GLASS_STRONG: u64 = raw("gfs.glass_strong");
const K_GFS_GLASS_HOVER: u64 = raw("gfs.glass_hover");
const K_GFS_GLASS_PRESS: u64 = raw("gfs.glass_press");
const K_GFS_GLASS_RIM_TOP: u64 = raw("gfs.glass_rim_top");
const K_GFS_GLASS_RIM_BOTTOM: u64 = raw("gfs.glass_rim_bottom");
const K_GFS_INK_RIM_TOP: u64 = raw("gfs.ink_rim_top");
const K_GFS_INK_RIM_BOTTOM: u64 = raw("gfs.ink_rim_bottom");
const K_GFS_JADE: u64 = raw("gfs.jade");
const K_GFS_JADE_WASH: u64 = raw("gfs.jade_wash");
const K_GFS_EMBER: u64 = raw("gfs.ember");
const K_GFS_EMBER_WASH: u64 = raw("gfs.ember_wash");
const K_GFS_SHADOW: u64 = raw("gfs.shadow");
const K_GFS_SHADOW_STRONG: u64 = raw("gfs.shadow_strong");
const K_GFS_CLEAR: u64 = raw("gfs.clear");

/// 直接按解析后的皮肤色板解析令牌，避免为每次响应式取色重建整套 Theme。
pub fn color_of(skin: &ResolvedSkin, token: ColorToken) -> Color {
    let p = skin.palette;
    let c = skin.components;
    let m = skin.materials;
    let rgba = match token {
        ColorToken::Surface => p.canvas,
        ColorToken::OnSurface => p.ink,
        ColorToken::SurfaceVariant => p.surface2,
        ColorToken::OnSurfaceVariant => p.ink2,
        ColorToken::Outline => p.hairline_strong,
        ColorToken::Primary => p.action,
        ColorToken::OnPrimary => p.on_action,
        ColorToken::Secondary => p.action_hover,
        ColorToken::OnSecondary => p.on_action,
        ColorToken::Tertiary => p.accent,
        ColorToken::OnTertiary => p.on_accent,
        ColorToken::Success => p.ok,
        ColorToken::Error => p.urgent,
        ColorToken::Shadow => m.shadow,
        ColorToken::Custom(key) => match key.raw() {
            k if k == K_GFS_CANVAS => p.canvas,
            k if k == K_GFS_SURFACE1 => p.surface1,
            k if k == K_GFS_SURFACE2 => p.surface2,
            k if k == K_GFS_HAIRLINE => p.hairline,
            k if k == K_GFS_HAIRLINE_STRONG => p.hairline_strong,
            k if k == K_GFS_INK => p.ink,
            k if k == K_GFS_INK2 => p.ink2,
            k if k == K_GFS_INK3 => p.ink3,
            k if k == K_GFS_HOVER => p.hover,
            k if k == K_GFS_PRESS => p.press,
            k if k == K_GFS_CONTROL => p.control,
            k if k == K_GFS_CONTROL_HOVER => p.control_hover,
            k if k == K_GFS_ACCENT => p.accent,
            k if k == K_GFS_ACCENT_INK => p.accent_ink,
            k if k == K_GFS_ON_ACCENT => p.on_accent,
            k if k == K_GFS_ACTION => p.action,
            k if k == K_GFS_ON_ACTION => p.on_action,
            k if k == K_GFS_ACTION_HOVER => p.action_hover,
            k if k == K_GFS_ACTION_ACTIVE => p.action_active,
            k if k == K_GFS_DOT_OFF => p.dot_off,
            k if k == K_GFS_PAPER => p.paper,
            k if k == K_GFS_ON_PAPER => p.on_paper,
            k if k == K_GFS_PAPER_DOT_OFF => p.paper_dot_off,
            k if k == K_GFS_RED => p.red,
            k if k == K_GFS_OK => p.ok,
            k if k == K_GFS_WARN => p.warn,
            k if k == K_GFS_URGENT => p.urgent,
            k if k == K_GFS_ON_URGENT => p.on_urgent,
            k if k == K_GFS_FLYOUT => p.flyout,
            k if k == K_GFS_TIP => p.tip,
            k if k == K_GFS_SCRIM => p.scrim,
            k if k == K_GFS_SCROLL_THUMB => p.scroll_thumb,
            k if k == K_GFS_SCROLL_THUMB_HOVER => p.scroll_thumb_hover,
            k if k == K_GFS_CHOICE_TRACK => c.choice_track,
            k if k == K_GFS_CHOICE_PILL => c.choice_pill,
            k if k == K_GFS_CHOICE_PILL_TEXT => c.choice_pill_text,
            k if k == K_GFS_CHOICE_TEXT => c.choice_text,
            k if k == K_GFS_CHOICE_PILL_BORDER => c.choice_pill_border,
            k if k == K_GFS_INPUT_BG => c.input_bg,
            k if k == K_GFS_INPUT_BORDER => c.input_border,
            k if k == K_GFS_INPUT_FOCUS_BORDER => c.input_focus_border,
            k if k == K_GFS_NAV_SELECTED_BG => c.nav_selected_bg,
            k if k == K_GFS_NAV_SELECTED_FG => c.nav_selected_fg,
            k if k == K_GFS_NAV_SELECTED_BORDER => c.nav_selected_border,
            k if k == K_GFS_TOAST_BG => c.toast_bg,
            k if k == K_GFS_TOAST_FG => c.toast_fg,
            k if k == K_GFS_TOAST_BORDER => c.toast_border,
            k if k == K_GFS_MENU_BG => c.menu_bg,
            k if k == K_GFS_MENU_HOVER => c.menu_hover,
            k if k == K_GFS_AIR_ICE => m.air_ice,
            k if k == K_GFS_AIR_SILVER => m.air_silver,
            k if k == K_GFS_AIR_MINT => m.air_mint,
            k if k == K_GFS_LAYER => m.layer,
            k if k == K_GFS_LAYER_STRONG => m.layer_strong,
            k if k == K_GFS_RIM_TOP => m.rim_top,
            k if k == K_GFS_RIM_BOTTOM => m.rim_bottom,
            k if k == K_GFS_GLASS => m.glass,
            k if k == K_GFS_GLASS_STRONG => m.glass_strong,
            k if k == K_GFS_GLASS_HOVER => m.glass_hover,
            k if k == K_GFS_GLASS_PRESS => m.glass_press,
            k if k == K_GFS_GLASS_RIM_TOP => m.glass_rim_top,
            k if k == K_GFS_GLASS_RIM_BOTTOM => m.glass_rim_bottom,
            k if k == K_GFS_INK_RIM_TOP => m.ink_rim_top,
            k if k == K_GFS_INK_RIM_BOTTOM => m.ink_rim_bottom,
            k if k == K_GFS_JADE => m.jade,
            k if k == K_GFS_JADE_WASH => m.jade_wash,
            k if k == K_GFS_EMBER => m.ember,
            k if k == K_GFS_EMBER_WASH => m.ember_wash,
            k if k == K_GFS_SHADOW => m.shadow,
            k if k == K_GFS_SHADOW_STRONG => m.shadow_strong,
            k if k == K_GFS_CLEAR => Rgba {
                r: 0,
                g: 0,
                b: 0,
                a: 0,
            },
            _ => return Color::rgb(255, 0, 255),
        },
    };
    color(rgba)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_every_shared_skin_times_two_schemes() {
        let mut ids = std::collections::BTreeSet::new();
        for spec in gfs_skin::skins() {
            for scheme in [ColorScheme::Light, ColorScheme::Dark] {
                assert!(ids.insert(theme_id(spec.id, scheme)));
            }
        }
        assert_eq!(ids.len(), gfs_skin::skins().len() * 2);
        assert!(ids.contains("gfs-default-dark"));
        assert!(ids.contains("gfs-nothing-light"));
        assert!(ids.contains("gfs-apple-dark"));
    }

    #[test]
    fn custom_tokens_follow_shared_palette() {
        for spec in gfs_skin::skins() {
            for scheme in [ColorScheme::Light, ColorScheme::Dark] {
                let skin = gfs_skin::resolve(spec.id, scheme);
                let check = |token: ColorToken, rgba: Rgba| {
                    let color = color_of(&skin, token);
                    assert_eq!(
                        (color.r, color.g, color.b, color.a),
                        (rgba.r, rgba.g, rgba.b, rgba.a),
                        "{} / {:?}",
                        spec.id,
                        scheme
                    );
                };
                check(CANVAS, skin.palette.canvas);
                check(SURFACE1, skin.palette.surface1);
                check(INK, skin.palette.ink);
                check(ACTION, skin.palette.action);
                check(MENU_BG, skin.components.menu_bg);
                check(MENU_HOVER, skin.components.menu_hover);
                check(NAV_SELECTED_BG, skin.components.nav_selected_bg);
                check(TOAST_BG, skin.components.toast_bg);
                check(GLASS, skin.materials.glass);
                check(SCROLL_THUMB, skin.palette.scroll_thumb);
            }
        }
    }
}
