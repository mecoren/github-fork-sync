//! Framework 皮肤包：受 Framework 设计语言启发的「工程纸 + 墨线 + 装配槽位」视觉体系。
//!
//! 只借鉴色彩、字体、圆角与排版语言，不使用 Framework 的商标、Logo 或业务素材。

mod palette;
mod tokens;

use crate::tokens::{FRAMEWORK_SKIN_ID, SkinSpec};

pub const SPEC: SkinSpec = SkinSpec {
    id: FRAMEWORK_SKIN_ID,
    name: "Framework",
    order: 40,
    amie: None,
    shape: tokens::SHAPE,
    motif: tokens::MOTIF,
    typography: tokens::TYPOGRAPHY,
    palettes: [palette::LIGHT, palette::DARK],
    components: [palette::COMPONENTS_LIGHT, palette::COMPONENTS_DARK],
    materials: None,
    figma: None,
    framework: Some([palette::FRAMEWORK_LIGHT, palette::FRAMEWORK_DARK]),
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
