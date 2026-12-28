//! Nothing 皮肤包；内部存储 ID 为 `nothing`。

mod palette;
mod tokens;

use crate::tokens::{NOTHING_SKIN_ID, SkinSpec};

pub const SPEC: SkinSpec = SkinSpec {
    id: NOTHING_SKIN_ID,
    name: "Nothing",
    order: 10,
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
    materials: None,
    nomos: None,
    remarkable: None,
    playdate: None,
    ikea: None,
    monzo: None,
    playstation: None,
    procreate: None,
    tailscale: None,
};
