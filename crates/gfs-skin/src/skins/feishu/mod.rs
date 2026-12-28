//! Feishu 皮肤包：受飞书 Lark 设计语言启发的「清透青蓝协同文档」视觉体系。
//!
//! 只借鉴色彩、字体、圆角与排版语言，不使用飞书 Lark 的商标、Logo 或业务素材。

mod palette;
mod tokens;

use crate::tokens::{FEISHU_SKIN_ID, SkinSpec};

pub const SPEC: SkinSpec = SkinSpec {
    id: FEISHU_SKIN_ID,
    name: "Feishu",
    order: 50,
    amie: None,
    shape: tokens::SHAPE,
    motif: tokens::MOTIF,
    typography: tokens::TYPOGRAPHY,
    palettes: [palette::LIGHT, palette::DARK],
    components: [palette::COMPONENTS_LIGHT, palette::COMPONENTS_DARK],
    materials: None,
    figma: None,
    framework: None,
    feishu: Some([palette::FEISHU_LIGHT, palette::FEISHU_DARK]),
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
