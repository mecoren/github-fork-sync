//! Monzo 皮肤包：受 Monzo 设计语言启发的「热珊瑚实物卡、深海军蓝与白色圆角账本」视觉体系。
//!
//! 只借鉴色彩、字体、圆角与排版语言，不使用 Monzo 的商标、Logo 或业务素材。

mod palette;
mod tokens;

use crate::tokens::{MONZO_SKIN_ID, SkinSpec};

pub const SPEC: SkinSpec = SkinSpec {
    id: MONZO_SKIN_ID,
    name: "Monzo",
    order: 110,
    shape: tokens::SHAPE,
    motif: tokens::MOTIF,
    typography: tokens::TYPOGRAPHY,
    palettes: [palette::LIGHT, palette::DARK],
    components: [palette::COMPONENTS_LIGHT, palette::COMPONENTS_DARK],
    materials: None,
    amie: None,
    figma: None,
    framework: None,
    feishu: None,
    teenage: None,
    nomos: None,
    remarkable: None,
    playdate: None,
    ikea: None,
    monzo: Some([palette::MONZO_LIGHT, palette::MONZO_DARK]),
    playstation: None,
    procreate: None,
    tailscale: None,
};
