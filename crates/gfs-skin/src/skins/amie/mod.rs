//! Amie 皮肤包：受 Amie 设计语言启发的「暖白日历纸、粉彩时间块、周条与物理愉悦」视觉体系。
//!
//! 只借鉴色彩、字体、圆角与排版语言，不使用 Amie 的商标、Logo 或业务素材。

mod palette;
mod tokens;

use crate::tokens::{AMIE_SKIN_ID, SkinSpec};

pub const SPEC: SkinSpec = SkinSpec {
    id: AMIE_SKIN_ID,
    name: "Amie",
    order: 100,
    shape: tokens::SHAPE,
    motif: tokens::MOTIF,
    typography: tokens::TYPOGRAPHY,
    palettes: [palette::LIGHT, palette::DARK],
    components: [palette::COMPONENTS_LIGHT, palette::COMPONENTS_DARK],
    materials: None,
    amie: Some([palette::AMIE_LIGHT, palette::AMIE_DARK]),
    figma: None,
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
