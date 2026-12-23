//! 内置皮肤注册表与解析。
//!
//! 每套皮肤位于 `skins/<id>/` 目录，提供 `SPEC`；新增皮肤只需新增目录、在
//! 本文件声明模块并把 `SPEC` 加入 `SKINS`。

pub mod apple;
pub mod default;
pub mod nothing;

use crate::color::ColorScheme;
use crate::tokens::{DEFAULT_SKIN_ID, MaterialTokens, ResolvedSkin, SkinPref, SkinSpec};

static SKINS: [SkinSpec; 3] = [default::SPEC, nothing::SPEC, apple::SPEC];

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
    use crate::tokens::{APPLE_SKIN_ID, NOTHING_SKIN_ID, NumberStyle, PageHeaderStyle};

    const fn c(hex: u32) -> Rgba {
        Rgba::rgb(hex)
    }

    #[test]
    fn registry_ids_are_unique_and_ordered() {
        let ids: Vec<_> = skins().iter().map(|skin| skin.id).collect();
        assert_eq!(ids, vec![DEFAULT_SKIN_ID, NOTHING_SKIN_ID, APPLE_SKIN_ID]);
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
