//! 内置皮肤注册表与解析。
//!
//! 每套皮肤位于 `skins/<id>/` 目录，提供 `SPEC`；新增皮肤只需新增目录、在
//! 本文件声明模块并把 `SPEC` 加入 `SKINS`。

pub mod amie;
pub mod apple;
pub mod default;
pub mod feishu;
pub mod figma;
pub mod framework;
pub mod ikea;
pub mod monzo;
pub mod nomos;
pub mod nothing;
pub mod playdate;
pub mod playstation;
pub mod procreate;
pub mod remarkable;
pub mod tailscale;
pub mod teenage;

use crate::color::ColorScheme;
use crate::tokens::{DEFAULT_SKIN_ID, MaterialTokens, ResolvedSkin, SkinPref, SkinSpec};

static SKINS: &[SkinSpec] = &[
    default::SPEC,
    nothing::SPEC,
    apple::SPEC,
    figma::SPEC,
    framework::SPEC,
    feishu::SPEC,
    teenage::SPEC,
    nomos::SPEC,
    remarkable::SPEC,
    playdate::SPEC,
    ikea::SPEC,
    amie::SPEC,
    monzo::SPEC,
    playstation::SPEC,
    procreate::SPEC,
    tailscale::SPEC,
];

/// 所有内置皮肤，按显示顺序排列。
pub fn skins() -> &'static [SkinSpec] {
    SKINS
}

/// 按 ID 查找内置皮肤；未知 ID 返回 `None`。
pub fn find(id: &str) -> Option<&'static SkinSpec> {
    let id = SkinPref::new(id);
    SKINS.iter().find(|skin| skin.id == id.as_str())
}

/// 解析皮肤 × 明暗；未知 ID 回退到默认皮肤。
pub fn resolve(id: &str, scheme: ColorScheme) -> ResolvedSkin {
    let spec = find(id).unwrap_or(&SKINS[0]);
    let index = scheme.index();
    let palette = spec.palettes[index];
    ResolvedSkin {
        id: spec.id,
        name: spec.name,
        scheme,
        palette,
        components: spec.components[index],
        shape: spec.shape,
        motif: spec.motif,
        typography: spec.typography,
        materials: spec
            .materials
            .map(|materials| materials[index])
            .unwrap_or_else(|| MaterialTokens::from_palette(&palette, spec.shape.flat)),
        amie: spec.amie.map(|amie| amie[index]),
        figma: spec.figma.map(|figma| figma[index]),
        framework: spec.framework.map(|framework| framework[index]),
        feishu: spec.feishu.map(|feishu| feishu[index]),
        teenage: spec.teenage.map(|teenage| teenage[index]),
        nomos: spec.nomos.map(|nomos| nomos[index]),
        remarkable: spec.remarkable.map(|remarkable| remarkable[index]),
        playdate: spec.playdate.map(|playdate| playdate[index]),
        ikea: spec.ikea.map(|ikea| ikea[index]),
        monzo: spec.monzo.map(|monzo| monzo[index]),
        playstation: spec.playstation.map(|playstation| playstation[index]),
        procreate: spec.procreate.map(|procreate| procreate[index]),
        tailscale: spec.tailscale.map(|tailscale| tailscale[index]),
    }
}

/// 默认皮肤在指定明暗下的解析结果。
pub fn default_skin(scheme: ColorScheme) -> ResolvedSkin {
    resolve(DEFAULT_SKIN_ID, scheme)
}

/// 供 UI 端遍历的皮肤选项：(id, 显示名)。
pub fn options() -> impl Iterator<Item = (&'static str, &'static str)> {
    SKINS.iter().map(|skin| (skin.id, skin.name))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::ColorScheme::{Dark, Light};
    use crate::color::Rgba;
    use crate::tokens::{
        AMIE_SKIN_ID, APPLE_SKIN_ID, FEISHU_SKIN_ID, FIGMA_SKIN_ID, FRAMEWORK_SKIN_ID,
        FontWeightToken, IKEA_SKIN_ID, MetricLayout, NOMOS_SKIN_ID, NOTHING_SKIN_ID, NumberStyle,
        PLAYDATE_SKIN_ID, PageHeaderStyle, REMARKABLE_SKIN_ID, StatusSymbolStyle, TEENAGE_SKIN_ID,
    };

    const fn c(hex: u32) -> Rgba {
        Rgba::rgb(hex)
    }

    const fn ca(hex: u32, a: u8) -> Rgba {
        Rgba::rgb_with_alpha(hex, a)
    }

    #[test]
    fn registry_ids_are_unique_and_ordered() {
        let ids: Vec<_> = skins().iter().map(|skin| skin.id).collect();
        assert_eq!(
            ids,
            vec![
                DEFAULT_SKIN_ID,
                NOTHING_SKIN_ID,
                APPLE_SKIN_ID,
                FIGMA_SKIN_ID,
                FRAMEWORK_SKIN_ID,
                FEISHU_SKIN_ID,
                TEENAGE_SKIN_ID,
                NOMOS_SKIN_ID,
                REMARKABLE_SKIN_ID,
                PLAYDATE_SKIN_ID,
                IKEA_SKIN_ID,
                AMIE_SKIN_ID,
                "monzo",
                "playstation",
                "procreate",
                "tailscale",
            ]
        );
        let mut names: Vec<_> = skins().iter().map(|skin| skin.name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), skins().len());
    }

    #[test]
    fn unknown_skin_falls_back_to_default_but_id_is_preserved() {
        let resolved = resolve("future-skin", Dark);
        assert_eq!(resolved.id, DEFAULT_SKIN_ID);
        assert_eq!(SkinPref::new("  Future-Skin ").as_str(), "Future-Skin");
        assert_eq!(SkinPref::new("nothing"), SkinPref::nothing());
        assert_eq!(SkinPref::new("Nothing"), SkinPref::nothing());
        assert_eq!(SkinPref::new("Figma").as_str(), FIGMA_SKIN_ID);
        assert_eq!(SkinPref::new("  FIGMA ").as_str(), FIGMA_SKIN_ID);
        assert_eq!(SkinPref::new("Framework").as_str(), FRAMEWORK_SKIN_ID);
        assert_eq!(SkinPref::new("  FRAMEWORK ").as_str(), FRAMEWORK_SKIN_ID);
        assert_eq!(SkinPref::new("Feishu").as_str(), FEISHU_SKIN_ID);
        assert_eq!(SkinPref::new("  FEISHU ").as_str(), FEISHU_SKIN_ID);
        assert_eq!(SkinPref::new("Teenage").as_str(), TEENAGE_SKIN_ID);
        assert_eq!(SkinPref::new("  TEENAGE ").as_str(), TEENAGE_SKIN_ID);
        assert_eq!(SkinPref::new("Nomos").as_str(), NOMOS_SKIN_ID);
        assert_eq!(SkinPref::new("  NOMOS ").as_str(), NOMOS_SKIN_ID);
        assert_eq!(SkinPref::new("reMarkable").as_str(), REMARKABLE_SKIN_ID);
        assert_eq!(SkinPref::new("  REMARKABLE ").as_str(), REMARKABLE_SKIN_ID);
        assert_eq!(SkinPref::new("Playdate").as_str(), PLAYDATE_SKIN_ID);
        assert_eq!(SkinPref::new("  PLAYDATE ").as_str(), PLAYDATE_SKIN_ID);
        assert_eq!(SkinPref::new("Amie").as_str(), AMIE_SKIN_ID);
        assert_eq!(SkinPref::new("  AMIE ").as_str(), AMIE_SKIN_ID);
        assert_eq!(SkinPref::new("PlayStation").as_str(), "playstation");
        assert_eq!(SkinPref::new("  PLAYSTATION ").as_str(), "playstation");
        assert_eq!(SkinPref::new("Playstation").as_str(), "playstation");
        assert_eq!(SkinPref::new("Procreate").as_str(), "procreate");
        assert_eq!(SkinPref::new("  PROCREATE ").as_str(), "procreate");
        assert_eq!(SkinPref::new("Tailscale").as_str(), "tailscale");
        assert_eq!(SkinPref::new("  TAILSCALE ").as_str(), "tailscale");
        assert!(find("future-skin").is_none());
    }

    #[test]
    fn default_palette_matches_the_linear_baseline() {
        let light = resolve(DEFAULT_SKIN_ID, Light);
        assert_eq!(light.palette.canvas, c(0xf6f6f7));
        assert_eq!(light.palette.surface1, c(0xffffff));
        assert_eq!(light.palette.accent, c(0x2b62ef));
        assert_eq!(light.palette.ink, c(0x1b1b1f));
        let dark = resolve(DEFAULT_SKIN_ID, Dark);
        assert_eq!(dark.palette.canvas, c(0x0e0e10));
        assert_eq!(dark.palette.surface1, c(0x161618));
        assert_eq!(dark.palette.accent, c(0x497ef7));
        assert_eq!(dark.palette.ink, c(0xededef));
        assert!(!dark.shape.flat);
        assert_eq!(dark.shape.panel_radius, 14.);
    }

    #[test]
    fn nothing_palette_and_motifs_match_the_existing_design() {
        let dark = resolve(NOTHING_SKIN_ID, Dark);
        assert_eq!(dark.name, "Nothing");
        assert_eq!(dark.palette.canvas, c(0x000000));
        assert_eq!(dark.palette.surface1, c(0x181818));
        assert_eq!(dark.palette.surface2, c(0x232323));
        assert_eq!(dark.palette.ink, c(0xffffff));
        assert_eq!(dark.palette.red, c(0xe5162f));
        assert_eq!(dark.palette.action, c(0xf4f4f4));
        assert_eq!(dark.palette.on_action, c(0x000000));
        assert_eq!(dark.shape.panel_radius, 26.);
        assert_eq!(dark.shape.control_radius, 999.);
        assert!(dark.shape.flat);
        assert_eq!(dark.motif.number_style, NumberStyle::DotMatrix);
        assert_eq!(dark.motif.page_header, PageHeaderStyle::Labeled);

        let light = resolve(NOTHING_SKIN_ID, Light);
        assert_eq!(light.palette.canvas, c(0xf4f4f4));
        assert_eq!(light.palette.surface1, c(0xffffff));
        assert_eq!(light.palette.ink, c(0x0a0a0a));
        assert_eq!(light.palette.red, c(0xc8102e));
        assert_eq!(light.palette.action, c(0x181818));
        assert_eq!(light.components.toast_bg, c(0x181818));
    }

    #[test]
    fn apple_skin_matches_the_liquid_glass_baseline() {
        let light = resolve(APPLE_SKIN_ID, Light);
        assert_eq!(light.name, "Apple");
        assert_eq!(light.palette.canvas, c(0xf3f4f6));
        assert_eq!(light.palette.ink, c(0x111114));
        assert_eq!(light.palette.ok, c(0x1a9e6f));
        assert_eq!(light.palette.urgent, c(0xd9480f));
        assert_eq!(light.shape.panel_radius, 26.);
        assert_eq!(light.shape.control_radius, 999.);
        assert!(light.materials.glass_effect);
        assert_eq!(light.materials.air_ice, c(0xe4ecf4));
        assert_eq!(light.materials.jade, c(0x1a9e6f));
        assert_eq!(light.motif.number_style, NumberStyle::Text);

        let dark = resolve(APPLE_SKIN_ID, Dark);
        assert_eq!(dark.palette.canvas, c(0x0e0f12));
        assert_eq!(dark.palette.ink, c(0xf2f3f5));
        assert_eq!(
            dark.materials.glass_strong,
            Rgba::rgb_with_alpha(0x1e1f24, 209)
        );
        assert!(dark.materials.glass_effect);

        let fallback = resolve(DEFAULT_SKIN_ID, Dark);
        assert!(!fallback.materials.glass_effect);
        assert_eq!(fallback.materials.layer, fallback.palette.surface1);
    }

    #[test]
    fn figma_skin_matches_the_canvas_inspector_baseline() {
        let light = resolve(FIGMA_SKIN_ID, Light);
        assert_eq!(light.name, "Figma");
        assert_eq!(light.palette.canvas, c(0xffffff));
        assert_eq!(light.palette.surface2, c(0xf5f5f5));
        assert_eq!(light.palette.hairline, c(0xe6e6e6));
        assert_eq!(light.palette.ink, c(0x000000));
        assert_eq!(light.palette.ink2, c(0x5e5e5e));
        assert_eq!(light.palette.ink3, c(0x9a9a9a));
        assert_eq!(light.palette.accent, c(0x0d99ff));
        assert_eq!(light.palette.action, c(0x000000));
        assert_eq!(light.palette.on_action, c(0xffffff));
        assert_eq!(light.palette.ok, c(0x24cb71));
        assert_eq!(light.palette.warn, c(0xff7237));
        assert_eq!(light.palette.urgent, c(0xff3737));
        assert_eq!(light.shape.panel_radius, 16.);
        assert_eq!(light.shape.control_radius, 999.);
        assert_eq!(light.shape.segment_track_radius, 8.);
        assert_eq!(light.shape.segment_pill_radius, 6.);
        assert_eq!(light.shape.menu_radius, 12.);
        assert_eq!(light.shape.metrics_height, 174.);
        assert_eq!(light.motif.metric_layout, MetricLayout::CanvasBand);
        assert_eq!(light.motif.page_header, PageHeaderStyle::Labeled);
        assert_eq!(light.typography.page_title_size, 34.);
        assert!(light.typography.detail_eyebrow);
        let figma = light.figma.expect("figma tokens");
        assert_eq!(figma.dot, c(0xd4d4d4));
        assert_eq!(figma.select_tint, c(0xe5f4ff));
        assert_eq!(
            figma.cursor,
            [
                c(0xff3737),
                c(0xff7237),
                c(0x874fff),
                c(0x00b6ff),
                c(0x24cb71)
            ]
        );
        assert_eq!(figma.tile_bg[0], c(0xe5f4ff));
        assert_eq!(figma.tile_fg[0], c(0x0d99ff));
        assert_eq!(figma.frame_radius, 12.);
        assert_eq!(light.components.nav_selected_bg, c(0xe5f4ff));
        assert_eq!(light.components.choice_pill, c(0xffffff));

        let dark = resolve(FIGMA_SKIN_ID, Dark);
        assert_eq!(dark.palette.canvas, c(0x111111));
        assert_eq!(dark.palette.surface2, c(0x1a1a1a));
        assert_eq!(dark.palette.ink, c(0xf5f5f5));
        assert_eq!(dark.palette.action, c(0xf5f5f5));
        assert_eq!(dark.palette.on_action, c(0x000000));
        assert_eq!(dark.components.nav_selected_bg, c(0x0f2f47));
        let dark_figma = dark.figma.expect("figma tokens");
        assert_eq!(dark_figma.dot, c(0x333333));
        assert_eq!(dark_figma.tile_bg[0], c(0x123a57));

        assert!(resolve(DEFAULT_SKIN_ID, Light).figma.is_none());
        assert!(resolve(APPLE_SKIN_ID, Light).figma.is_none());
    }

    #[test]
    fn framework_skin_matches_the_engineering_sheet_baseline() {
        let light = resolve(FRAMEWORK_SKIN_ID, Light);
        assert_eq!(light.name, "Framework");
        assert_eq!(light.palette.canvas, c(0xf4f6f8));
        assert_eq!(light.palette.surface1, c(0xffffff));
        assert_eq!(light.palette.surface2, c(0xe9edf1));
        assert_eq!(light.palette.hairline, c(0xe1e5ea));
        assert_eq!(light.palette.hairline_strong, c(0xb9c0c8));
        assert_eq!(light.palette.ink, c(0x15181c));
        assert_eq!(light.palette.ink2, c(0x565d66));
        assert_eq!(light.palette.ink3, c(0x8a929b));
        assert_eq!(light.palette.accent, c(0x15181c));
        assert_eq!(light.palette.action, c(0x15181c));
        assert_eq!(light.palette.on_action, c(0xffffff));
        assert_eq!(light.palette.ok, c(0x2e8b57));
        assert_eq!(light.palette.urgent, c(0x15181c));
        assert!(light.shape.flat);
        assert_eq!(light.shape.panel_radius, 12.);
        assert_eq!(light.shape.control_radius, 999.);
        assert_eq!(light.shape.chip_radius, 4.);
        assert_eq!(light.shape.metrics_height, 140.);
        assert_eq!(light.motif.metric_layout, MetricLayout::SlotStrip);
        assert_eq!(light.motif.page_header, PageHeaderStyle::Labeled);
        assert_eq!(light.typography.page_title_size, 28.);
        assert!(light.typography.detail_eyebrow);
        let framework = light.framework.expect("framework tokens");
        assert_eq!(framework.steel, c(0xd3d8de));
        assert_eq!(framework.orange, c(0xf45a27));
        assert_eq!(framework.orange_ink, c(0xc8431a));
        assert_eq!(framework.orange_wash, c(0xfdebe3));
        assert_eq!(framework.ok, c(0x2e8b57));
        assert_eq!(framework.contact, Rgba::rgb_with_alpha(0x15181c, 15));
        assert_eq!(light.components.choice_track, c(0xe9edf1));
        assert_eq!(light.components.choice_pill, c(0xffffff));
        assert_eq!(light.components.nav_selected_bg, c(0xffffff));
        assert_eq!(light.components.input_focus_border, c(0x15181c));

        let dark = resolve(FRAMEWORK_SKIN_ID, Dark);
        assert_eq!(dark.palette.canvas, c(0x101214));
        assert_eq!(dark.palette.surface1, c(0x181b1f));
        assert_eq!(dark.palette.surface2, c(0x0c0e10));
        assert_eq!(dark.palette.hairline, c(0x2a2f35));
        assert_eq!(dark.palette.hairline_strong, c(0x4a515a));
        assert_eq!(dark.palette.ink, c(0xeef1f4));
        assert_eq!(dark.palette.action, c(0xeef1f4));
        assert_eq!(dark.palette.on_action, c(0x101214));
        let dark_framework = dark.framework.expect("framework tokens");
        assert_eq!(dark_framework.steel, c(0x3a4047));
        assert_eq!(dark_framework.orange, c(0xf45a27));
        assert_eq!(dark_framework.orange_wash, c(0x3a1c10));

        assert!(resolve(DEFAULT_SKIN_ID, Light).framework.is_none());
        assert!(resolve(APPLE_SKIN_ID, Light).framework.is_none());
    }

    #[test]
    fn feishu_skin_matches_the_morning_mist_document_baseline() {
        let light = resolve(FEISHU_SKIN_ID, Light);
        assert_eq!(light.name, "Feishu");
        assert_eq!(light.palette.canvas, c(0xf7f9fc));
        assert_eq!(light.palette.surface1, c(0xffffff));
        assert_eq!(light.palette.surface2, c(0xf0f2f5));
        assert_eq!(light.palette.hairline, c(0xdee0e3));
        assert_eq!(light.palette.ink, c(0x1f2329));
        assert_eq!(light.palette.ink2, c(0x646a73));
        assert_eq!(light.palette.ink3, c(0x8f959e));
        assert_eq!(light.palette.accent, c(0x3370ff));
        assert_eq!(light.palette.action, c(0x3370ff));
        assert_eq!(light.palette.on_action, c(0xffffff));
        assert_eq!(light.palette.ok, c(0x00a28e));
        assert_eq!(light.palette.warn, c(0xde7802));
        assert_eq!(light.palette.urgent, c(0xf54a45));
        assert_eq!(light.shape.panel_radius, 12.);
        assert_eq!(light.shape.control_radius, 8.);
        assert_eq!(light.shape.chip_radius, 4.);
        assert_eq!(light.shape.metrics_height, 104.);
        assert!(light.shape.flat);
        assert_eq!(light.motif.metric_layout, MetricLayout::DocCards);
        assert_eq!(light.motif.page_header, PageHeaderStyle::Document);
        assert_eq!(light.typography.page_title_size, 26.);
        assert_eq!(
            light.typography.page_title_weight,
            FontWeightToken::Semibold
        );
        assert_eq!(light.typography.empty_title_size, 16.);
        assert_eq!(light.typography.empty_title_weight, FontWeightToken::Medium);
        assert!(light.typography.detail_eyebrow);
        let feishu = light.feishu.expect("feishu tokens");
        assert_eq!(feishu.primary, c(0x3370ff));
        assert_eq!(feishu.teal, c(0x00d6b9));
        assert_eq!(feishu.teal_ink, c(0x00a28e));
        assert_eq!(feishu.indigo, c(0x133c9a));
        assert_eq!(feishu.ai_lilac, c(0x8e6cff));
        assert_eq!(feishu.blue_wash, c(0xf0f4ff));
        assert_eq!(feishu.blue_tint, c(0xe1eaff));
        assert_eq!(feishu.wathet, c(0xebf1ff));
        assert_eq!(feishu.teal_wash, c(0xd9f5f0));
        assert_eq!(feishu.orange_wash, c(0xfff1e5));
        assert_eq!(feishu.orange_ink, c(0xde7802));
        assert_eq!(feishu.purple_wash, c(0xf2edff));
        assert_eq!(feishu.purple_ink, c(0x7f3bf5));
        assert_eq!(feishu.red_wash, c(0xffece8));
        assert_eq!(feishu.red_ink, c(0xd83931));
        assert_eq!(feishu.card_border, c(0xe4e6ea));
        assert_eq!(feishu.line_soft, c(0xeff0f1));
        assert_eq!(feishu.aura_blue, Rgba::rgb_with_alpha(0x3370ff, 46));
        assert_eq!(feishu.aura_teal, Rgba::rgb_with_alpha(0x00d6b9, 56));
        assert_eq!(feishu.card_shadow, Rgba::rgb_with_alpha(0x1f2329, 15));
        assert_eq!(light.components.nav_selected_bg, c(0xf0f4ff));
        assert_eq!(light.components.input_focus_border, c(0x3370ff));
        assert_eq!(light.components.menu_hover, c(0xf0f4ff));

        let dark = resolve(FEISHU_SKIN_ID, Dark);
        assert_eq!(dark.palette.canvas, c(0x0f1216));
        assert_eq!(dark.palette.surface1, c(0x171b21));
        assert_eq!(dark.palette.ink, c(0xedeff2));
        assert_eq!(dark.palette.action, c(0x3370ff));
        assert_eq!(dark.palette.on_action, c(0xffffff));
        let dark_feishu = dark.feishu.expect("feishu dark tokens");
        assert_eq!(dark_feishu.primary, c(0x4e83fd));
        assert_eq!(dark_feishu.blue_wash, c(0x16233f));
        assert_eq!(dark_feishu.card_border, c(0x2a3038));

        assert!(resolve(DEFAULT_SKIN_ID, Light).feishu.is_none());
        assert!(resolve(APPLE_SKIN_ID, Light).feishu.is_none());
        assert!(resolve(FIGMA_SKIN_ID, Light).feishu.is_none());
        assert!(resolve(FRAMEWORK_SKIN_ID, Light).feishu.is_none());
    }

    #[test]
    fn teenage_skin_matches_the_aluminium_screen_baseline() {
        let light = resolve(TEENAGE_SKIN_ID, Light);
        assert_eq!(light.name, "Teenage Engineering");
        assert_eq!(light.palette.canvas, c(0xffffff));
        assert_eq!(light.palette.surface1, c(0xffffff));
        assert_eq!(light.palette.surface2, c(0xf5f5f5));
        assert_eq!(light.palette.hairline, c(0xe5e5e5));
        assert_eq!(light.palette.hairline_strong, c(0xcccccc));
        assert_eq!(light.palette.ink, c(0x0f0e12));
        assert_eq!(light.palette.ink2, c(0x767676));
        assert_eq!(light.palette.ink3, c(0xb2b2b2));
        assert_eq!(light.palette.accent, c(0x0f0e12));
        assert_eq!(light.palette.action, c(0xf05a24));
        assert_eq!(light.palette.on_action, c(0xffffff));
        assert_eq!(light.palette.ok, c(0x006837));
        assert_eq!(light.palette.urgent, c(0xb81d13));
        assert!(light.shape.flat);
        assert_eq!(light.shape.panel_radius, 12.);
        assert_eq!(light.shape.control_radius, 8.);
        assert_eq!(light.shape.chip_radius, 4.);
        assert_eq!(light.shape.metrics_height, 158.);
        assert_eq!(light.motif.metric_layout, MetricLayout::ScreenBoard);
        assert_eq!(light.motif.page_header, PageHeaderStyle::Model);
        assert_eq!(light.typography.page_title_size, 34.);
        assert_eq!(light.typography.page_title_weight, FontWeightToken::Thin);
        assert_eq!(light.typography.detail_title_weight, FontWeightToken::Light);
        assert_eq!(light.typography.dialog_title_weight, FontWeightToken::Light);
        let teenage = light.teenage.expect("teenage tokens");
        assert_eq!(teenage.body, c(0xf5f5f5));
        assert_eq!(teenage.rule, c(0xe5e5e5));
        assert_eq!(teenage.key_edge, c(0xcccccc));
        assert_eq!(teenage.key_white, c(0xffffff));
        assert_eq!(teenage.screen, c(0x0f0e12));
        assert_eq!(teenage.orange, c(0xf05a24));
        assert_eq!(teenage.blue, c(0x0071bb));
        assert_eq!(teenage.green, c(0x006837));
        assert_eq!(teenage.yellow, c(0xfab413));
        assert_eq!(teenage.red, c(0xb81d13));
        assert_eq!(teenage.screen_off, Rgba::rgb_with_alpha(0xffffff, 18));
        assert_eq!(light.components.input_bg, c(0xf5f5f5));
        assert_eq!(light.components.input_focus_border, c(0x0f0e12));

        let dark = resolve(TEENAGE_SKIN_ID, Dark);
        assert_eq!(dark.palette.canvas, c(0x0f0e12));
        assert_eq!(dark.palette.surface1, c(0x17161b));
        assert_eq!(dark.palette.ink, c(0xf5f5f2));
        assert_eq!(dark.palette.action, c(0xf05a24));
        let dark_teenage = dark.teenage.expect("teenage dark tokens");
        assert_eq!(dark_teenage.body, c(0x1e1c22));
        assert_eq!(dark_teenage.screen, c(0x08070a));
        assert_eq!(dark_teenage.orange, c(0xff6b33));
        assert_eq!(dark_teenage.blue, c(0x4ba8e8));

        assert!(resolve(DEFAULT_SKIN_ID, Light).teenage.is_none());
        assert!(resolve(APPLE_SKIN_ID, Light).teenage.is_none());
        assert!(resolve(FIGMA_SKIN_ID, Light).teenage.is_none());
        assert!(resolve(FRAMEWORK_SKIN_ID, Light).teenage.is_none());
        assert!(resolve(FEISHU_SKIN_ID, Light).teenage.is_none());
    }

    #[test]
    fn nomos_skin_matches_the_silver_dial_baseline() {
        let light = resolve(NOMOS_SKIN_ID, Light);
        assert_eq!(light.name, "Nomos");
        assert_eq!(light.palette.canvas, c(0xf2f1ec));
        assert_eq!(light.palette.surface1, c(0xfaf9f6));
        assert_eq!(light.palette.surface2, c(0xe9e7e0));
        assert_eq!(light.palette.hairline, Rgba::rgb_with_alpha(0x151515, 46));
        assert_eq!(light.palette.ink, c(0x151515));
        assert_eq!(light.palette.ink2, c(0x6b6a66));
        assert_eq!(light.palette.accent, c(0x2a4b9b));
        assert_eq!(light.palette.action, c(0x2a4b9b));
        assert_eq!(light.palette.on_action, c(0xf2f1ec));
        assert_eq!(light.palette.red, c(0xd23a2a));
        assert_eq!(light.shape.panel_radius, 2.);
        assert_eq!(light.shape.control_radius, 999.);
        assert_eq!(light.shape.chip_radius, 2.);
        assert_eq!(light.shape.metrics_height, 236.);
        assert!(light.shape.flat);
        assert_eq!(light.motif.metric_layout, MetricLayout::DialBand);
        assert_eq!(light.motif.page_header, PageHeaderStyle::Dial);
        assert_eq!(light.typography.page_title_size, 34.);
        assert_eq!(light.typography.page_title_weight, FontWeightToken::Light);
        assert_eq!(light.typography.detail_title_weight, FontWeightToken::Light);
        assert_eq!(light.typography.dialog_title_weight, FontWeightToken::Light);
        assert!(light.typography.detail_eyebrow);
        let nomos = light.nomos.expect("nomos tokens");
        assert_eq!(nomos.silver, c(0xf2f1ec));
        assert_eq!(nomos.frosted, c(0xfaf9f6));
        assert_eq!(nomos.print, c(0x151515));
        assert_eq!(nomos.graphite, c(0x6b6a66));
        assert_eq!(nomos.blue, c(0x2a4b9b));
        assert_eq!(nomos.red, c(0xd23a2a));
        assert_eq!(nomos.rule, Rgba::rgb_with_alpha(0x151515, 46));
        assert_eq!(nomos.rule_soft, Rgba::rgb_with_alpha(0x151515, 31));
        assert_eq!(nomos.stripe, Rgba::rgb_with_alpha(0x151515, 8));
        assert_eq!(light.components.input_bg, c(0xfaf9f6));
        assert_eq!(light.components.input_focus_border, c(0x2a4b9b));
        assert_eq!(light.components.toast_bg, c(0xfaf9f6));
        assert_eq!(light.components.menu_bg, c(0xfaf9f6));
        assert!(!light.components.shadow);

        let dark = resolve(NOMOS_SKIN_ID, Dark);
        assert_eq!(dark.palette.canvas, c(0x161615));
        assert_eq!(dark.palette.surface1, c(0x1d1d1b));
        assert_eq!(dark.palette.ink, c(0xf1efe8));
        assert_eq!(dark.palette.accent, c(0x8fa8e0));
        assert_eq!(dark.palette.red, c(0xe05b4d));
        let dark_nomos = dark.nomos.expect("nomos dark tokens");
        assert_eq!(dark_nomos.silver, c(0x161615));
        assert_eq!(dark_nomos.frosted, c(0x1d1d1b));
        assert_eq!(dark_nomos.blue, c(0x8fa8e0));
        assert_eq!(dark_nomos.red, c(0xe05b4d));

        assert!(resolve(DEFAULT_SKIN_ID, Light).nomos.is_none());
        assert!(resolve(APPLE_SKIN_ID, Light).nomos.is_none());
        assert!(resolve(FIGMA_SKIN_ID, Light).nomos.is_none());
        assert!(resolve(FRAMEWORK_SKIN_ID, Light).nomos.is_none());
        assert!(resolve(FEISHU_SKIN_ID, Light).nomos.is_none());
        assert!(resolve(TEENAGE_SKIN_ID, Light).nomos.is_none());
    }

    #[test]
    fn remarkable_skin_matches_the_paper_ink_highlighter_baseline() {
        let light = resolve(REMARKABLE_SKIN_ID, Light);
        assert_eq!(light.name, "reMarkable");
        assert_eq!(light.palette.canvas, c(0xeeede8));
        assert_eq!(light.palette.surface1, c(0xf7f6f2));
        assert_eq!(light.palette.ink, c(0x1c1c1a));
        assert_eq!(light.palette.ink2, c(0x77756f));
        assert_eq!(light.palette.accent, c(0x1c1c1a));
        assert_eq!(light.palette.accent_ink, c(0x1c1c1a));
        assert_eq!(light.palette.action, c(0x1c1c1a));
        assert_eq!(light.palette.on_action, c(0xf7f6f2));
        assert_eq!(light.palette.urgent, c(0x1c1c1a));
        assert_eq!(light.palette.red, c(0x1c1c1a));
        assert_ne!(light.palette.canvas, c(0xffffff));
        assert_ne!(light.palette.ink, c(0x000000));
        assert_eq!(light.shape.panel_radius, 2.);
        assert_eq!(light.shape.control_radius, 4.);
        assert_eq!(light.shape.table_radius, 0.);
        assert_eq!(light.shape.checkbox_radius, 1.);
        assert_eq!(light.shape.metrics_height, 196.);
        assert!(light.shape.flat);
        assert_eq!(light.motif.metric_layout, MetricLayout::AnnotatedPage);
        assert_eq!(light.motif.page_header, PageHeaderStyle::Notebook);
        assert_eq!(light.motif.status_symbol, StatusSymbolStyle::Monochrome);
        assert_eq!(light.motif.number_style, NumberStyle::Text);
        assert_eq!(light.typography.page_title_size, 32.);
        assert_eq!(light.typography.page_title_weight, FontWeightToken::Light);
        assert_eq!(light.typography.detail_title_weight, FontWeightToken::Light);
        assert_eq!(light.typography.empty_title_weight, FontWeightToken::Light);
        assert_eq!(light.typography.dialog_title_weight, FontWeightToken::Light);
        let remarkable = light.remarkable.expect("remarkable tokens");
        assert_eq!(remarkable.paper, c(0xeeede8));
        assert_eq!(remarkable.sheet, c(0xf7f6f2));
        assert_eq!(remarkable.ink, c(0x1c1c1a));
        assert_eq!(remarkable.graphite, c(0x77756f));
        assert_eq!(remarkable.highlighter, c(0xeed65c));
        assert_eq!(remarkable.dot, ca(0x1c1c1a, 41));
        assert_eq!(remarkable.rule, ca(0x1c1c1a, 23));
        assert_eq!(remarkable.hairline, ca(0x1c1c1a, 26));
        assert_eq!(remarkable.contact, ca(0x1c1c1a, 15));
        assert_eq!(light.components.nav_selected_bg, ca(0x1c1c1a, 0));
        assert_eq!(light.components.input_focus_border, c(0x1c1c1a));
        assert!(!light.components.shadow);

        let dark = resolve(REMARKABLE_SKIN_ID, Dark);
        assert_eq!(dark.palette.canvas, c(0x22211f));
        assert_eq!(dark.palette.surface1, c(0x2b2a27));
        assert_eq!(dark.palette.ink, c(0xeceae2));
        assert_eq!(dark.palette.action, c(0xeceae2));
        assert_eq!(dark.palette.on_action, c(0x22211f));
        assert_eq!(dark.remarkable.unwrap().highlighter, c(0xeed65c));

        assert!(resolve(DEFAULT_SKIN_ID, Light).remarkable.is_none());
        assert!(resolve(APPLE_SKIN_ID, Light).remarkable.is_none());
        assert!(resolve(FIGMA_SKIN_ID, Light).remarkable.is_none());
        assert!(resolve(FRAMEWORK_SKIN_ID, Light).remarkable.is_none());
        assert!(resolve(FEISHU_SKIN_ID, Light).remarkable.is_none());
        assert!(resolve(TEENAGE_SKIN_ID, Light).remarkable.is_none());
        assert!(resolve(NOMOS_SKIN_ID, Light).remarkable.is_none());
    }

    #[test]
    fn playdate_skin_matches_the_yellow_body_and_reflective_screen_baseline() {
        let light = resolve(PLAYDATE_SKIN_ID, Light);
        assert_eq!(light.name, "Playdate");
        assert_eq!(light.palette.canvas, c(0xffc72c));
        assert_eq!(light.palette.surface1, c(0xb1aea7));
        assert_eq!(light.palette.ink, c(0x1d1c18));
        assert_eq!(light.palette.ink2, c(0x1d1c18));
        assert_eq!(light.palette.ink3, c(0x1d1c18));
        assert_eq!(light.palette.accent, c(0x312f28));
        assert_eq!(light.palette.on_accent, c(0xb1aea7));
        assert_eq!(light.palette.action, c(0x1d1c18));
        assert_eq!(light.palette.on_action, c(0xffc72c));
        assert_eq!(light.palette.red, c(0x1d1c18));
        assert_eq!(light.palette.urgent, c(0x1d1c18));
        assert!(light.shape.flat);
        assert_eq!(light.shape.panel_radius, 8.);
        assert_eq!(light.shape.segment_pill_radius, 4.);
        assert_eq!(light.shape.metrics_height, 188.);
        assert_eq!(light.motif.metric_layout, MetricLayout::PixelBoard);
        assert_eq!(light.motif.number_style, NumberStyle::Pixel);
        assert_eq!(light.motif.page_header, PageHeaderStyle::Handheld);
        assert_eq!(light.motif.status_symbol, StatusSymbolStyle::Monochrome);
        assert_eq!(light.typography.page_title_size, 30.);
        assert_eq!(
            light.typography.page_title_weight,
            FontWeightToken::Semibold
        );
        assert_eq!(light.components.choice_pill, c(0x1d1c18));
        assert_eq!(light.components.choice_pill_text, c(0xffc72c));
        assert_eq!(light.components.input_bg, c(0xb1aea7));
        assert_eq!(light.components.input_focus_border, c(0x1d1c18));
        assert!(!light.components.shadow);
        let playdate = light.playdate.expect("playdate tokens");
        assert_eq!(playdate.body, c(0xffc72c));
        assert_eq!(playdate.screen, c(0xb1aea7));
        assert_eq!(playdate.ink, c(0x1d1c18));
        assert_eq!(playdate.shade, c(0xe2a700));
        assert_eq!(playdate.pixel, c(0x312f28));

        // 暗色是关机态：机身变暗，反射屏与像素黑保持不变。
        let dark = resolve(PLAYDATE_SKIN_ID, Dark);
        assert_eq!(dark.palette.canvas, c(0x322a16));
        assert_eq!(dark.palette.surface1, c(0xb1aea7));
        assert_eq!(dark.palette.ink, c(0xf5e7be));
        let dark_playdate = dark.playdate.expect("playdate dark tokens");
        assert_eq!(dark_playdate.body, c(0x322a16));
        assert_eq!(dark_playdate.screen, c(0xb1aea7));
        assert_eq!(dark_playdate.pixel, c(0x312f28));
        assert_eq!(dark_playdate.ink, c(0xf5e7be));

        for other in [
            DEFAULT_SKIN_ID,
            NOTHING_SKIN_ID,
            APPLE_SKIN_ID,
            FIGMA_SKIN_ID,
            FRAMEWORK_SKIN_ID,
            FEISHU_SKIN_ID,
            TEENAGE_SKIN_ID,
            NOMOS_SKIN_ID,
            REMARKABLE_SKIN_ID,
        ] {
            assert!(resolve(other, Light).playdate.is_none());
        }
    }

    #[test]
    fn ikea_skin_matches_the_price_tag_baseline() {
        let light = resolve(IKEA_SKIN_ID, Light);
        assert_eq!(light.name, "IKEA");
        assert_eq!(light.palette.canvas, c(0xffffff));
        assert_eq!(light.palette.surface1, c(0xffffff));
        assert_eq!(light.palette.surface2, c(0xf5f5f5));
        assert_eq!(light.palette.hairline, c(0xdfdfdf));
        assert_eq!(light.palette.hairline_strong, c(0x111111));
        assert_eq!(light.palette.ink, c(0x111111));
        assert_eq!(light.palette.ink2, c(0x484848));
        assert_eq!(light.palette.ink3, c(0x767676));
        assert_eq!(light.palette.accent, c(0x0058a3));
        assert_eq!(light.palette.action, c(0x0058a3));
        assert_eq!(light.palette.on_action, c(0xffffff));
        assert_eq!(light.palette.red, c(0xcc0008));
        assert_eq!(light.palette.urgent, c(0xcc0008));
        assert!(light.shape.flat);
        assert_eq!(light.shape.panel_radius, 0.);
        assert_eq!(light.shape.control_radius, 999.);
        assert_eq!(light.shape.chip_radius, 999.);
        assert_eq!(light.shape.row_icon_radius, 0.);
        assert_eq!(light.shape.menu_radius, 0.);
        assert_eq!(light.shape.metrics_height, 190.);
        assert_eq!(light.motif.metric_layout, MetricLayout::PriceTag);
        assert_eq!(light.motif.page_header, PageHeaderStyle::Headline);
        assert_eq!(light.typography.page_title_size, 34.);
        assert_eq!(light.typography.page_title_weight, FontWeightToken::Bold);
        assert_eq!(light.typography.detail_title_weight, FontWeightToken::Bold);
        assert!(light.typography.detail_eyebrow);
        let ikea = light.ikea.expect("ikea tokens");
        assert_eq!(ikea.ink, c(0x111111));
        assert_eq!(ikea.shelf, c(0xf5f5f5));
        assert_eq!(ikea.line, c(0xdfdfdf));
        assert_eq!(ikea.rule, c(0xc9d7e6));
        assert_eq!(ikea.blue, c(0x0058a3));
        assert_eq!(ikea.yellow, c(0xffdb00));
        assert_eq!(ikea.on_yellow, c(0x111111));
        assert_eq!(ikea.new, c(0xcc0008));
        assert_eq!(ikea.pencil_wood, c(0xe8c48a));
        assert_eq!(ikea.pencil_tip, c(0xf2d9a8));
        assert_eq!(ikea.pencil_lead, c(0x3a3a3a));
        assert_eq!(light.components.choice_pill, c(0x111111));
        assert_eq!(light.components.choice_pill_text, c(0xffffff));
        assert_eq!(light.components.input_bg, c(0xf5f5f5));
        assert_eq!(light.components.input_focus_border, c(0x0058a3));
        assert_eq!(light.components.nav_selected_bg, c(0xf5f5f5));
        assert_eq!(light.components.menu_bg, c(0xffffff));
        assert!(!light.components.shadow);

        let dark = resolve(IKEA_SKIN_ID, Dark);
        assert_eq!(dark.palette.canvas, c(0x1a1917));
        assert_eq!(dark.palette.surface1, c(0x242320));
        assert_eq!(dark.palette.ink, c(0xf2efe6));
        assert_eq!(dark.palette.action, c(0x0058a3));
        assert_eq!(dark.palette.on_action, c(0xffffff));
        let dark_ikea = dark.ikea.expect("ikea dark tokens");
        assert_eq!(dark_ikea.yellow, c(0xffdb00));
        assert_eq!(dark_ikea.on_yellow, c(0x111111));
        assert_eq!(dark_ikea.blue, c(0x4c9ad6));
        assert_eq!(dark_ikea.new, c(0xff5f55));

        assert!(resolve(DEFAULT_SKIN_ID, Light).ikea.is_none());
        assert!(resolve(APPLE_SKIN_ID, Light).ikea.is_none());
        assert!(resolve(NOMOS_SKIN_ID, Light).ikea.is_none());
        assert!(resolve(TEENAGE_SKIN_ID, Light).ikea.is_none());
    }

    #[test]
    fn monzo_skin_pref_normalizes_case_and_whitespace() {
        assert_eq!(SkinPref::new("Monzo").as_str(), "monzo");
        assert_eq!(SkinPref::new("  MONZO ").as_str(), "monzo");
        assert_eq!(SkinPref::new("monzo").as_str(), "monzo");
        let json = serde_json::to_string(&SkinPref::new("MONZO")).unwrap();
        assert_eq!(json, "\"monzo\"");
        let parsed: SkinPref = serde_json::from_str("\" Monzo \"").unwrap();
        assert_eq!(parsed.as_str(), "monzo");
    }

    #[test]
    fn monzo_skin_is_registered_with_ledger_palette() {
        let spec = find("monzo").expect("monzo registered");
        assert_eq!(spec.order, 110);
        let light = resolve("monzo", Light);
        assert_eq!(light.id, "monzo");
        assert_eq!(light.name, "Monzo");
        assert_eq!(light.palette.canvas, c(0xeef1f5));
        assert_eq!(light.palette.surface1, c(0xffffff));
        assert_eq!(light.palette.surface2, c(0xf4f6fa));
        assert_eq!(light.palette.ink, c(0x091723));
        assert_eq!(light.palette.ink2, c(0x6b7585));
        assert_eq!(light.palette.hairline, c(0xe3e7ee));
        assert_eq!(light.palette.accent, c(0xff4f40));
        assert_eq!(light.palette.action, c(0x091723));
        assert_eq!(light.palette.on_action, c(0xffffff));
        assert_ne!(light.palette.ink, c(0x000000));
        assert!(light.shape.flat);
        assert_eq!(light.shape.panel_radius, 22.);
        assert_eq!(light.shape.control_radius, 999.);
        assert_eq!(light.shape.row_icon_radius, 999.);
        assert_eq!(light.shape.checkbox_radius, 999.);
        assert_eq!(light.shape.metrics_height, 248.);
        assert_eq!(light.motif.metric_layout, MetricLayout::CoralLedger);
        assert_eq!(light.motif.page_header, PageHeaderStyle::Ledger);
        assert_eq!(light.motif.number_style, NumberStyle::Text);
        assert_eq!(light.motif.status_symbol, StatusSymbolStyle::Semantic);
        assert_eq!(light.typography.page_title_size, 32.);
        assert_eq!(light.typography.page_title_weight, FontWeightToken::Bold);
        assert!(light.typography.detail_eyebrow);
        assert_eq!(light.components.nav_selected_bg, ca(0x091723, 20));
        assert_eq!(light.components.choice_pill, c(0x091723));
        assert_eq!(light.components.input_focus_border, c(0x091723));
        let monzo = light.monzo.expect("monzo tokens");
        assert_eq!(monzo.coral, c(0xff4f40));
        assert_eq!(monzo.on_coral, c(0xffffff));
        assert_eq!(monzo.coral_ink, c(0xd93829));
        assert_eq!(monzo.coral_shadow, ca(0xff4f40, 64));
        assert_eq!(monzo.card_rim, ca(0xffffff, 46));
        assert_eq!(monzo.chip_fill, ca(0xffffff, 56));
        assert_eq!(monzo.horizon, ca(0xffffff, 77));
        assert_eq!(monzo.bar_track, ca(0x091723, 41));
        assert_eq!(monzo.glass_pill, ca(0x091723, 20));
        assert_eq!(monzo.pot_peach, c(0xffd9c7));
        assert_eq!(monzo.pot_mint, c(0xcdeee9));
        assert_eq!(monzo.pot_lilac, c(0xe4ddfb));

        let dark = resolve("monzo", Dark);
        assert_eq!(dark.palette.canvas, c(0x0b1823));
        assert_eq!(dark.palette.surface1, c(0x132433));
        assert_eq!(dark.palette.ink, c(0xf3f6fa));
        assert_eq!(dark.palette.action, c(0xf3f6fa));
        assert_eq!(dark.palette.on_action, c(0x091723));
        let dark_monzo = dark.monzo.expect("dark monzo tokens");
        assert_eq!(dark_monzo.coral, c(0xff4f40));
        assert_eq!(dark_monzo.on_coral, c(0xffffff));
        assert_eq!(dark_monzo.pot_peach, c(0x3b2b24));

        assert!(resolve(DEFAULT_SKIN_ID, Light).monzo.is_none());
        for other in skins() {
            if other.id != "monzo" {
                assert!(
                    resolve(other.id, Light).monzo.is_none(),
                    "{} must not carry monzo tokens",
                    other.id
                );
            }
        }
    }

    #[test]
    fn amie_skin_matches_the_warm_calendar_baseline() {
        let light = resolve(AMIE_SKIN_ID, Light);
        assert_eq!(light.id, "amie");
        assert_eq!(light.name, "Amie");
        assert_eq!(light.palette.canvas, c(0xfbfaf7));
        assert_eq!(light.palette.surface1, c(0xffffff));
        assert_eq!(light.palette.surface2, c(0xf2f0eb));
        assert_eq!(light.palette.hairline, c(0xedebe6));
        assert_eq!(light.palette.ink, c(0x1e1d1b));
        assert_eq!(light.palette.ink2, c(0x8f8c86));
        assert_eq!(light.palette.ink3, c(0xc4c1ba));
        assert_eq!(light.palette.accent, c(0xff5f57));
        assert_eq!(light.palette.action, c(0x1e1d1b));
        assert_eq!(light.palette.on_action, c(0xffffff));
        assert_eq!(light.palette.ok, c(0x1d7a47));
        assert_eq!(light.palette.warn, c(0xb85b12));
        assert_eq!(light.palette.urgent, c(0xc7354b));

        assert!(!light.shape.flat);
        assert_eq!(light.shape.panel_radius, 16.);
        assert_eq!(light.shape.control_radius, 999.);
        assert_eq!(light.shape.segment_pill_radius, 999.);
        assert_eq!(light.shape.chip_radius, 999.);
        assert_eq!(light.shape.row_icon_radius, 10.);
        assert_eq!(light.shape.menu_radius, 16.);
        assert_eq!(light.shape.menu_item_radius, 10.);
        assert_eq!(light.shape.checkbox_radius, 999.);
        assert_eq!(light.shape.metrics_height, 68.);

        assert_eq!(light.motif.metric_layout, MetricLayout::AgendaBand);
        assert_eq!(light.motif.page_header, PageHeaderStyle::Agenda);
        assert_eq!(light.motif.number_style, NumberStyle::Text);
        assert_eq!(light.typography.page_title_size, 30.);
        assert_eq!(light.typography.page_title_weight, FontWeightToken::Bold);
        assert_eq!(
            light.typography.detail_title_weight,
            FontWeightToken::Semibold
        );
        assert_eq!(light.typography.empty_title_size, 17.);

        let amie = light.amie.expect("amie tokens");
        assert_eq!(amie.paper, c(0xfbfaf7));
        assert_eq!(amie.card, c(0xffffff));
        assert_eq!(amie.muted, c(0x8f8c86));
        assert_eq!(amie.faint, c(0xc4c1ba));
        assert_eq!(amie.coral, c(0xff5f57));
        assert_eq!(
            amie.fill,
            [
                c(0xffe4e4),
                c(0xffebd9),
                c(0xfff4c2),
                c(0xddf4e5),
                c(0xdfedff),
                c(0xece6ff)
            ]
        );
        assert_eq!(
            amie.ink_on_fill,
            [
                c(0xc7354b),
                c(0xb85b12),
                c(0x8a6a00),
                c(0x1d7a47),
                c(0x1e63c4),
                c(0x5d3fc4)
            ]
        );
        assert_eq!(
            amie.edge,
            [
                c(0xff7a8a),
                c(0xff9f45),
                c(0xf5c518),
                c(0x3cc47c),
                c(0x4c9bff),
                c(0x9b7bff)
            ]
        );
        // 规范示例：第 5 位（index 4）为天蓝。
        assert_eq!(amie.fill[4], c(0xdfedff));
        assert!(light.components.shadow);
        assert_eq!(light.components.input_bg, c(0xffffff));
        assert_eq!(light.components.input_border, c(0xedebe6));
        assert_eq!(light.components.nav_selected_bg, c(0x1e1d1b));

        let dark = resolve(AMIE_SKIN_ID, Dark);
        assert_eq!(dark.palette.canvas, c(0x1b1a18));
        assert_eq!(dark.palette.surface1, c(0x252422));
        assert_eq!(dark.palette.ink, c(0xf4f2ec));
        assert_eq!(dark.palette.action, c(0xf4f2ec));
        assert_eq!(dark.palette.on_action, c(0x1b1a18));
        assert_eq!(dark.palette.accent, c(0xff5f57));
        let dark_amie = dark.amie.expect("dark amie tokens");
        assert_eq!(dark_amie.coral, c(0xff5f57));
        assert_eq!(dark_amie.edge[4], c(0x4c9bff));

        for other in [
            DEFAULT_SKIN_ID,
            NOTHING_SKIN_ID,
            APPLE_SKIN_ID,
            FIGMA_SKIN_ID,
            FRAMEWORK_SKIN_ID,
            FEISHU_SKIN_ID,
            TEENAGE_SKIN_ID,
            NOMOS_SKIN_ID,
            REMARKABLE_SKIN_ID,
            PLAYDATE_SKIN_ID,
            IKEA_SKIN_ID,
        ] {
            assert!(resolve(other, Light).amie.is_none());
        }
    }

    #[test]
    fn playstation_skin_matches_the_deep_sea_focus_ring_baseline() {
        let spec = find("playstation").expect("playstation registered");
        assert_eq!(spec.order, 120);
        assert_eq!(spec.name, "PlayStation");
        let dark = resolve("playstation", Dark);
        assert_eq!(dark.id, "playstation");
        assert_eq!(dark.name, "PlayStation");
        assert_eq!(dark.palette.canvas, c(0x030817));
        assert_eq!(dark.palette.surface1, ca(0x0f1c36, 184));
        assert_eq!(dark.palette.ink, c(0xf4f7fb));
        assert_eq!(dark.palette.ink2, c(0x8e9bb4));
        assert_eq!(dark.palette.accent, c(0x0070d1));
        assert_eq!(dark.palette.action, c(0x0070d1));
        assert_eq!(dark.palette.on_action, c(0xf4f7fb));
        assert_ne!(dark.palette.canvas, c(0x000000));
        assert!(dark.shape.flat);
        assert_eq!(dark.shape.panel_radius, 20.);
        assert_eq!(dark.shape.control_radius, 999.);
        assert_eq!(dark.shape.row_icon_radius, 12.);
        assert_eq!(dark.shape.checkbox_radius, 999.);
        assert_eq!(dark.shape.metrics_height, 256.);
        assert_eq!(dark.motif.metric_layout, MetricLayout::HomeRow);
        assert_eq!(dark.motif.page_header, PageHeaderStyle::Console);
        assert_eq!(dark.motif.number_style, NumberStyle::Text);
        assert_eq!(dark.typography.page_title_size, 32.);
        assert_eq!(dark.typography.page_title_weight, FontWeightToken::Light);
        assert_eq!(dark.typography.detail_title_weight, FontWeightToken::Light);
        assert_eq!(dark.typography.empty_title_weight, FontWeightToken::Light);
        assert!(dark.typography.detail_eyebrow);
        let ps = dark.playstation.expect("playstation tokens");
        assert_eq!(ps.abyss, c(0x030817));
        assert_eq!(ps.beam, c(0x0a3a8c));
        assert_eq!(ps.glass, ca(0x0f1c36, 184));
        assert_eq!(ps.white, c(0xf4f7fb));
        assert_eq!(ps.ps_blue, c(0x0070d1));
        assert_eq!(ps.glow, c(0x3c9bff));
        assert_eq!(ps.symbol_triangle, c(0x3fd1a8));
        assert_eq!(ps.symbol_circle, c(0xff5a6e));
        assert_eq!(ps.symbol_cross, c(0x7fa8ff));
        assert_eq!(ps.symbol_square, c(0xf08bd0));
        assert_eq!(ps.focus_ring, c(0xf4f7fb));
        assert_eq!(ps.focus_gap, c(0x030817));
        assert_eq!(ps.needle_dim, ca(0x0070d1, 140));
        assert_eq!(ps.bar_track, ca(0xffffff, 26));
        assert_eq!(dark.components.nav_selected_bg, c(0xf4f7fb));
        assert_eq!(dark.components.nav_selected_fg, c(0x030817));
        assert_eq!(dark.components.choice_track, ca(0xffffff, 0));
        assert_eq!(dark.components.input_focus_border, c(0xf4f7fb));

        // 亮色是浅海白昼同构映射：冷调海雾底、白玻璃面、墨色焦点框，PS Blue 不变。
        let light = resolve("playstation", Light);
        assert_eq!(light.palette.canvas, c(0xe9f0f9));
        assert_eq!(light.palette.ink, c(0x07162e));
        assert_eq!(light.palette.action, c(0x0070d1));
        assert_eq!(light.palette.on_action, c(0xffffff));
        let light_ps = light.playstation.expect("light playstation tokens");
        assert_eq!(light_ps.beam, c(0x6fa8f0));
        assert_eq!(light_ps.ps_blue, c(0x0070d1));
        assert_eq!(light_ps.focus_ring, c(0x07162e));
        assert_eq!(light_ps.focus_gap, c(0xe9f0f9));

        assert!(resolve(DEFAULT_SKIN_ID, Dark).playstation.is_none());
        for other in skins() {
            if other.id != "playstation" {
                assert!(
                    resolve(other.id, Dark).playstation.is_none(),
                    "{} must not carry playstation tokens",
                    other.id
                );
            }
        }
    }

    #[test]
    fn procreate_skin_matches_the_canvas_stroke_baseline() {
        let spec = find("procreate").expect("procreate registered");
        assert_eq!(spec.order, 120);
        assert_eq!(spec.name, "Procreate");

        let dark = resolve("procreate", Dark);
        assert_eq!(dark.palette.canvas, c(0x0e0e10));
        assert_eq!(dark.palette.surface1, c(0x1c1c1e));
        assert_eq!(dark.palette.surface2, c(0x2a2a2d));
        assert_eq!(dark.palette.hairline, ca(0xffffff, 20));
        assert_eq!(dark.palette.ink, c(0xf2f2f2));
        assert_eq!(dark.palette.ink2, c(0x9a9a9f));
        assert_eq!(dark.palette.ink3, c(0x5a5a5f));
        assert_eq!(dark.palette.accent, c(0x2f7bf5));
        assert_eq!(dark.palette.action, c(0x2f7bf5));
        assert_eq!(dark.palette.on_action, c(0xffffff));
        assert_ne!(dark.palette.ink, c(0x000000));
        assert!(dark.shape.flat);
        assert_eq!(dark.shape.panel_radius, 13.);
        assert_eq!(dark.shape.control_radius, 8.);
        assert_eq!(dark.shape.menu_radius, 13.);
        assert_eq!(dark.shape.checkbox_radius, 4.);
        assert_eq!(dark.shape.metrics_height, 252.);
        assert_eq!(dark.motif.metric_layout, MetricLayout::BrushBoard);
        assert_eq!(dark.motif.page_header, PageHeaderStyle::Gallery);
        assert_eq!(dark.typography.page_title_size, 22.);
        assert_eq!(dark.typography.page_title_weight, FontWeightToken::Semibold);
        assert_eq!(dark.typography.detail_title_size, 28.);
        assert_eq!(dark.typography.detail_title_weight, FontWeightToken::Bold);
        assert_eq!(dark.typography.dialog_title_size, 15.);
        assert!(!dark.typography.detail_eyebrow);

        let procreate = dark.procreate.expect("procreate tokens");
        assert_eq!(procreate.void, c(0x050506));
        assert_eq!(procreate.bg, c(0x0e0e10));
        assert_eq!(procreate.chrome, c(0x1c1c1e));
        assert_eq!(procreate.panel, c(0x2a2a2d));
        assert_eq!(procreate.ink, c(0xf2f2f2));
        assert_eq!(procreate.ink2, c(0x9a9a9f));
        assert_eq!(procreate.ink3, c(0x5a5a5f));
        assert_eq!(procreate.hair, ca(0xffffff, 20));
        assert_eq!(procreate.blue, c(0x2f7bf5));
        assert_eq!(procreate.on_blue, c(0xffffff));
        assert_eq!(procreate.row_selected, c(0x2f7bf5));
        assert_eq!(procreate.grid, ca(0xffffff, 20));
        // 画布永远比工具层与面板更黑。
        assert!(procreate.void.r < procreate.bg.r && procreate.bg.r < procreate.chrome.r);

        let light = resolve("procreate", Light);
        assert_eq!(light.palette.canvas, c(0xe8e8ec));
        assert_eq!(light.palette.surface2, c(0xffffff));
        let light_p = light.procreate.expect("light procreate tokens");
        // 亮色工作台里画布仍是最深的黑，蓝与白色笔触不变。
        assert_eq!(light_p.void, c(0x050506));
        assert_eq!(light_p.blue, c(0x2f7bf5));
        assert_eq!(light_p.stroke, c(0xf2f2f2));
        assert!(light_p.void.r < light_p.bg.r);

        for other in skins() {
            if other.id != "procreate" {
                assert!(
                    resolve(other.id, Dark).procreate.is_none(),
                    "{} must not carry procreate tokens",
                    other.id
                );
            }
        }
    }

    #[test]
    fn tailscale_skin_matches_the_warm_paper_topology_baseline() {
        let spec = find("tailscale").expect("tailscale registered");
        assert_eq!(spec.order, 130);
        assert_eq!(spec.name, "Tailscale");

        let light = resolve("tailscale", Light);
        assert_eq!(light.id, "tailscale");
        assert_eq!(light.palette.canvas, c(0xf9f7f6));
        assert_eq!(light.palette.surface1, c(0xffffff));
        assert_eq!(light.palette.surface2, c(0xf2efee));
        assert_eq!(light.palette.hairline, c(0xeeebea));
        assert_eq!(light.palette.hairline_strong, c(0xdad6d5));
        assert_eq!(light.palette.ink, c(0x2e2d2d));
        assert_eq!(light.palette.ink2, c(0x706e6d));
        assert_eq!(light.palette.ink3, c(0xafacab));
        assert_eq!(light.palette.accent, c(0x4b70cc));
        assert_eq!(light.palette.accent_ink, c(0x3d5fb8));
        assert_eq!(light.palette.action, c(0x4b70cc));
        assert_eq!(light.palette.on_action, c(0xffffff));
        assert_eq!(light.palette.ok, c(0x1ea672));
        assert_eq!(light.palette.urgent, c(0xc4453a));
        assert_eq!(light.palette.paper, c(0x1f1e1e));
        assert_eq!(light.palette.on_paper, c(0xffffff));
        assert_ne!(light.palette.canvas, c(0xffffff));
        assert!(light.shape.flat);
        assert_eq!(light.shape.panel_radius, 10.);
        assert_eq!(light.shape.control_radius, 8.);
        assert_eq!(light.shape.segment_track_radius, 0.);
        assert_eq!(light.shape.chip_radius, 4.);
        assert_eq!(light.shape.row_icon_radius, 8.);
        assert_eq!(light.shape.menu_radius, 10.);
        assert_eq!(light.shape.table_radius, 10.);
        assert_eq!(light.shape.checkbox_radius, 4.);
        assert_eq!(light.shape.metrics_height, 224.);
        assert_eq!(light.motif.metric_layout, MetricLayout::TopologyBand);
        assert_eq!(light.motif.page_header, PageHeaderStyle::Breadcrumb);
        assert_eq!(light.motif.status_symbol, StatusSymbolStyle::Semantic);
        assert_eq!(light.motif.number_style, NumberStyle::Text);
        assert_eq!(light.typography.page_title_size, 30.);
        assert_eq!(
            light.typography.page_title_weight,
            FontWeightToken::Semibold
        );
        assert_eq!(light.typography.detail_title_size, 22.);
        assert_eq!(
            light.typography.detail_title_weight,
            FontWeightToken::Semibold
        );
        assert!(light.typography.detail_eyebrow);
        assert_eq!(light.typography.empty_title_size, 17.);
        assert_eq!(light.typography.dialog_title_size, 17.);
        let ts = light.tailscale.expect("tailscale tokens");
        assert_eq!(ts.ink0, c(0x1f1e1e));
        assert_eq!(ts.edge, c(0xdad6d5));
        assert_eq!(ts.blue_wash, c(0xf0f5ff));
        assert_eq!(ts.blue_ink, c(0x3d5fb8));
        assert_eq!(ts.green, c(0x1ea672));
        assert_eq!(ts.anchor, c(0x1f1e1e));
        assert_eq!(ts.on_anchor, c(0xffffff));
        assert_eq!(ts.grid_dot, ca(0xdad6d5, 128));
        assert_eq!(ts.bar_track, ca(0x706e6d, 89));
        assert_eq!(ts.card_shadow, ca(0x1f1e1e, 13));
        assert_eq!(light.components.nav_selected_bg, c(0xf0f5ff));
        assert_eq!(light.components.input_focus_border, c(0x4b70cc));
        assert_eq!(light.components.menu_hover, c(0xf0f5ff));

        let dark = resolve("tailscale", Dark);
        assert_eq!(dark.palette.canvas, c(0x1b1a19));
        assert_eq!(dark.palette.surface1, c(0x242322));
        assert_eq!(dark.palette.ink, c(0xe5e1dd));
        assert_eq!(dark.palette.accent, c(0x7c99e0));
        assert_eq!(dark.palette.action, c(0x5b7ed6));
        // 暗色也保持暖调：红通道高于蓝通道。
        assert!(dark.palette.canvas.r > dark.palette.canvas.b);
        let dark_ts = dark.tailscale.expect("dark tailscale tokens");
        assert_eq!(dark_ts.edge, c(0x474442));
        assert_eq!(dark_ts.blue_wash, c(0x222b3f));
        assert_eq!(dark_ts.green, c(0x38bc8a));
        assert_eq!(dark_ts.anchor, c(0x0f0e0e));

        for other in skins() {
            if other.id != "tailscale" {
                assert!(
                    resolve(other.id, Light).tailscale.is_none(),
                    "{} must not carry tailscale tokens",
                    other.id
                );
            }
        }
    }

    #[test]
    fn skin_pref_round_trips_unknown_values() {
        let pref = SkinPref::new("Sea-Salt");
        let json = serde_json::to_string(&pref).unwrap();
        assert_eq!(json, "\"Sea-Salt\"");
        let parsed: SkinPref = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.as_str(), "Sea-Salt");
        let empty: SkinPref = serde_json::from_str("\"  \"").unwrap();
        assert_eq!(empty, SkinPref::default());
    }
}
