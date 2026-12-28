//! IKEA 皮肤包：受 IKEA 设计语言启发的「黄价签、商品吊牌、装配说明书、纸卷尺与购物清单」视觉体系。
//!
//! 只借鉴色彩、字体、圆角与排版语言，不使用 IKEA 的商标、Logo 或业务素材。

mod palette;
mod tokens;

use crate::tokens::{IKEA_SKIN_ID, SkinSpec};

pub const SPEC: SkinSpec = SkinSpec {
    id: IKEA_SKIN_ID,
    name: "IKEA",
    order: 80,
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
    teenage: None,
    nomos: None,
    remarkable: None,
    playdate: None,
    ikea: Some([palette::IKEA_LIGHT, palette::IKEA_DARK]),
    monzo: None,
    playstation: None,
    procreate: None,
    tailscale: None,
};
