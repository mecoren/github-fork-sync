//! Apple 皮肤包：使用 iOS 26 Liquid Glass 启发的空气底、近白卡片与墨色玻璃控制层。

mod palette;
mod tokens;

use crate::tokens::{APPLE_SKIN_ID, SkinSpec};

pub const SPEC: SkinSpec = SkinSpec {
    id: APPLE_SKIN_ID,
    name: "Apple",
    order: 20,
    amie: None,
    shape: tokens::SHAPE,
    motif: tokens::MOTIF,
    typography: tokens::TYPOGRAPHY,
    palettes: [palette::LIGHT, palette::DARK],
    components: [palette::COMPONENTS_LIGHT, palette::COMPONENTS_DARK],
    figma: None,
    framework: None,
    feishu: None,
    teenage: None,
    materials: Some([palette::MATERIALS_LIGHT, palette::MATERIALS_DARK]),
    nomos: None,
    remarkable: None,
    playdate: None,
    ikea: None,
    monzo: None,
    playstation: None,
    procreate: None,
    tailscale: None,
};
