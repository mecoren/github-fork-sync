//! Figma 皮肤包：受 Figma 设计语言启发的「画布 + 检查器」视觉体系。
//!
//! 只借鉴色彩、字体、圆角与排版语言，不使用 Figma 的商标、Logo 或业务素材。

mod palette;
mod tokens;

use crate::tokens::{FIGMA_SKIN_ID, SkinSpec};

pub const SPEC: SkinSpec = SkinSpec {
    id: FIGMA_SKIN_ID,
    name: "Figma",
    order: 30,
    amie: None,
    shape: tokens::SHAPE,
    motif: tokens::MOTIF,
    typography: tokens::TYPOGRAPHY,
    palettes: [palette::LIGHT, palette::DARK],
    components: [palette::COMPONENTS_LIGHT, palette::COMPONENTS_DARK],
    materials: None,
    figma: Some([palette::FIGMA_LIGHT, palette::FIGMA_DARK]),
    framework: None,
    feishu: None,
    teenage: None,
    nomos: None,
    remarkable: None,
    playdate: None,
    ikea: None,
    monzo: None,
    playstation: None,
    procreate: None,
    tailscale: None,
};
