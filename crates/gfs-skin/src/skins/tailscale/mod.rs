//! Tailscale 皮肤包：受 Tailscale 设计语言启发的「暖白纸上的私网拓扑、等宽地址与近黑结果节点」视觉体系。
//!
//! 只借鉴色彩、字体、圆角与排版语言，不使用 Tailscale 的商标、3×3 点阵 Logo 图形或业务素材。

mod palette;
mod tokens;

use crate::tokens::{SkinSpec, TAILSCALE_SKIN_ID};

pub const SPEC: SkinSpec = SkinSpec {
    id: TAILSCALE_SKIN_ID,
    name: "Tailscale",
    order: 130,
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
    monzo: None,
    playstation: None,
    procreate: None,
    tailscale: Some([palette::TAILSCALE_LIGHT, palette::TAILSCALE_DARK]),
};
