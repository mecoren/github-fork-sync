//! Teenage Engineering 皮肤包：受 Teenage Engineering 设计语言启发的「铝壳仪器说明书 / 黑色点阵小屏」视觉体系。
//!
//! 只借鉴色彩、字体、圆角与排版语言，不使用 Teenage Engineering 的商标、Logo 或业务素材。

mod palette;
mod tokens;

use crate::tokens::{SkinSpec, TEENAGE_SKIN_ID};

pub const SPEC: SkinSpec = SkinSpec {
    id: TEENAGE_SKIN_ID,
    name: "Teenage Engineering",
    order: 60,
    amie: None,
    shape: tokens::SHAPE,
    motif: tokens::MOTIF,
    typography: tokens::TYPOGRAPHY,
    palettes: [palette::LIGHT, palette::DARK],
    components: [palette::COMPONENTS_LIGHT, palette::COMPONENTS_DARK],
    materials: None,
    figma: None,
    framework: None,
    feishu: None,
    teenage: Some([palette::TEENAGE_LIGHT, palette::TEENAGE_DARK]),
    nomos: None,
    remarkable: None,
    playdate: None,
    ikea: None,
    monzo: None,
    playstation: None,
    procreate: None,
    tailscale: None,
};
