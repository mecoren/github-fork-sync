//! 默认皮肤包。

mod palette;
mod tokens;

use crate::tokens::{DEFAULT_SKIN_ID, SkinSpec};

pub const SPEC: SkinSpec = SkinSpec {
    id: DEFAULT_SKIN_ID,
    name: "默认",
    order: 0,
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
