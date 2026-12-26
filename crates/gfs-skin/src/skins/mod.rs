//! 内置皮肤注册表与解析。
//!
//! 每套皮肤位于 `skins/<id>/` 目录，提供 `SPEC`；新增皮肤只需新增目录、在
//! 本文件声明模块并把 `SPEC` 加入 `SKINS`。

pub mod apple;
pub mod default;
pub mod figma;
pub mod framework;
pub mod nothing;

use crate::color::ColorScheme;
use crate::tokens::{DEFAULT_SKIN_ID, MaterialTokens, ResolvedSkin, SkinPref, SkinSpec};

static SKINS: [SkinSpec; 5] = [
    default::SPEC,
    nothing::SPEC,
    apple::SPEC,
    figma::SPEC,
    framework::SPEC,
];

/// 所有内置皮肤，按显示顺序排列。
pub fn skins() -> &'static [SkinSpec] {
    &SKINS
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
        figma: spec.figma.map(|figma| figma[index]),
        framework: spec.framework.map(|framework| framework[index]),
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
        APPLE_SKIN_ID, FIGMA_SKIN_ID, FRAMEWORK_SKIN_ID, MetricLayout, NOTHING_SKIN_ID,
        NumberStyle, PageHeaderStyle,
    };

    const fn c(hex: u32) -> Rgba {
        Rgba::rgb(hex)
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
                FRAMEWORK_SKIN_ID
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
